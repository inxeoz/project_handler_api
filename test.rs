// Cargo.toml
/*
[package]
name = "file-manager-api"
version = "0.1.0"
edition = "2021"

[dependencies]
warp = "0.3"
tokio = { version = "1.0", features = ["full"] }
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"
dotenv = "0.15"
*/

// .env (example file)
/*
# Root folder path for file management
# Can be relative or absolute path
ROOT_FOLDER_PATH=./managed_files

# Alternative examples:
# ROOT_FOLDER_PATH=/home/user/documents
# ROOT_FOLDER_PATH=C:\Users\username\Documents\FileManager (Windows)
# ROOT_FOLDER_PATH=./data/uploads
*/
