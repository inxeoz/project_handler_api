// config.rs
use std::env;
use std::path::PathBuf;

#[derive(Debug, Clone)]
pub struct Config {
    pub root_folder_path: String,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            root_folder_path: "files".to_string(),
        }
    }
}

pub fn load_config() -> Config {
    // Load .env file if it exists
    dotenv::dotenv().ok();

    let root_folder_path = env::var("ROOT_FOLDER_PATH").unwrap_or_else(|_| "files".to_string());

    // Validate and normalize the path
    let root_folder_path = PathBuf::from(root_folder_path)
        .canonicalize()
        .unwrap_or_else(|_| {
            // If canonicalize fails (path doesn't exist), use the original path
            PathBuf::from(env::var("ROOT_FOLDER_PATH").unwrap_or_else(|_| "files".to_string()))
        })
        .to_string_lossy()
        .to_string();

    println!("Loading configuration:");
    println!("  ROOT_FOLDER_PATH: {}", root_folder_path);

    Config { root_folder_path }
}
