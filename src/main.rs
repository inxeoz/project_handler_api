// main.rs
mod config;
mod handlers;
mod models;
mod routes;
mod utils;

use std::fs;
use warp::Filter;

#[tokio::main]
async fn main() {
    // Load configuration from .env file
    let config = config::load_config();

    // Create the root directory if it doesn't exist
    let _ = fs::create_dir_all(&config.root_folder_path);

    println!("Root folder path: {}", config.root_folder_path);

    // CORS configuration
    
    let cors = warp::cors()
        .allow_any_origin()
        .allow_headers(vec!["content-type"])
        .allow_methods(vec!["GET", "POST", "PUT", "DELETE"]);

    let routes = routes::create_routes(config).with(cors);

    println!("File Manager API Server starting on http://127.0.0.1:3030");
    println!("Available endpoints:");
    println!("  GET    /api/file/<path>           - Get file content");
    println!("  GET    /api/folder/<path>         - Get folder contents");
    println!("  GET    /api/folder                - Get root folder contents");
    println!("  POST   /api/file/<path>/write     - Write content to file");
    println!("  PUT    /api/file/<path>/rename    - Rename file");
    println!("  PUT    /api/folder/<path>/rename  - Rename folder");
    println!("  DELETE /api/file/<path>           - Delete file");
    println!("  DELETE /api/folder/<path>         - Delete folder");
    println!("  POST   /api/file/<path>           - Create new file");
    println!("  POST   /api/folder/<path>         - Create new folder");

    warp::serve(routes).run(([127, 0, 0, 1], 3030)).await;
}
