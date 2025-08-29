// models.rs
use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize)]
pub struct WriteFileRequest {
    pub content: String,
}

#[derive(Debug, Deserialize)]
pub struct RenameRequest {
    pub new_name: String,
}

#[derive(Debug, Serialize)]
pub struct FileResponse {
    pub name: String,
    pub content: String,
    pub size: u64,
}

#[derive(Debug, Serialize)]
pub struct FolderItem {
    pub name: String,
    pub is_file: bool,
    pub size: Option<u64>,
}

#[derive(Debug, Serialize)]
pub struct FolderResponse {
    pub path: String,
    pub items: Vec<FolderItem>,
}

#[derive(Debug, Serialize)]
pub struct ApiResponse {
    pub success: bool,
    pub message: String,
}

#[derive(Debug, Serialize)]
pub struct ErrorResponse {
    pub error: String,
}

