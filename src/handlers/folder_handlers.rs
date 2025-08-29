// handlers/folder_handlers.rs
use crate::config::Config;
use crate::models::*;
use crate::utils::sanitize_path;
use tokio::fs as async_fs;
use warp::http::StatusCode;

pub async fn get_folder_handler(
    path: String,
    config: Config,
) -> Result<impl warp::Reply, warp::Rejection> {
    let folder_path = if path.is_empty() {
        ".".to_string()
    } else {
        path
    };

    match sanitize_path(&folder_path, &config.root_folder_path) {
        Ok(dir_path) => match async_fs::read_dir(&dir_path).await {
            Ok(mut entries) => {
                let mut items = Vec::new();

                while let Ok(Some(entry)) = entries.next_entry().await {
                    if let Ok(metadata) = entry.metadata().await {
                        let name = entry.file_name().to_string_lossy().to_string();
                        let is_file = metadata.is_file();
                        let size = if is_file { Some(metadata.len()) } else { None };

                        items.push(FolderItem {
                            name,
                            is_file,
                            size,
                        });
                    }
                }

                let response = FolderResponse {
                    path: folder_path,
                    items,
                };

                Ok(warp::reply::with_status(
                    warp::reply::json(&response),
                    StatusCode::OK,
                ))
            }
            Err(_) => {
                let error = ErrorResponse {
                    error: "Folder not found or cannot be read".to_string(),
                };
                Ok(warp::reply::with_status(
                    warp::reply::json(&error),
                    StatusCode::NOT_FOUND,
                ))
            }
        },
        Err(err) => {
            let error = ErrorResponse {
                error: err.to_string(),
            };
            Ok(warp::reply::with_status(
                warp::reply::json(&error),
                StatusCode::BAD_REQUEST,
            ))
        }
    }
}

pub async fn rename_folder_handler(
    path: String,
    request: RenameRequest,
    config: Config,
) -> Result<impl warp::Reply, warp::Rejection> {
    match sanitize_path(&path, &config.root_folder_path) {
        Ok(old_path) => {
            if let Some(parent) = old_path.parent() {
                let new_path = parent.join(&request.new_name);

                match async_fs::rename(&old_path, &new_path).await {
                    Ok(_) => {
                        let response = ApiResponse {
                            success: true,
                            message: "Folder renamed successfully".to_string(),
                        };
                        Ok(warp::reply::with_status(
                            warp::reply::json(&response),
                            StatusCode::OK,
                        ))
                    }
                    Err(_) => {
                        let error = ErrorResponse {
                            error: "Failed to rename folder".to_string(),
                        };
                        Ok(warp::reply::with_status(
                            warp::reply::json(&error),
                            StatusCode::INTERNAL_SERVER_ERROR,
                        ))
                    }
                }
            } else {
                let error = ErrorResponse {
                    error: "Invalid folder path".to_string(),
                };
                Ok(warp::reply::with_status(
                    warp::reply::json(&error),
                    StatusCode::BAD_REQUEST,
                ))
            }
        }
        Err(err) => {
            let error = ErrorResponse {
                error: err.to_string(),
            };
            Ok(warp::reply::with_status(
                warp::reply::json(&error),
                StatusCode::BAD_REQUEST,
            ))
        }
    }
}

pub async fn delete_folder_handler(
    path: String,
    config: Config,
) -> Result<impl warp::Reply, warp::Rejection> {
    match sanitize_path(&path, &config.root_folder_path) {
        Ok(folder_path) => match async_fs::remove_dir_all(&folder_path).await {
            Ok(_) => {
                let response = ApiResponse {
                    success: true,
                    message: "Folder deleted successfully".to_string(),
                };
                Ok(warp::reply::with_status(
                    warp::reply::json(&response),
                    StatusCode::OK,
                ))
            }
            Err(_) => {
                let error = ErrorResponse {
                    error: "Failed to delete folder or folder not found".to_string(),
                };
                Ok(warp::reply::with_status(
                    warp::reply::json(&error),
                    StatusCode::NOT_FOUND,
                ))
            }
        },
        Err(err) => {
            let error = ErrorResponse {
                error: err.to_string(),
            };
            Ok(warp::reply::with_status(
                warp::reply::json(&error),
                StatusCode::BAD_REQUEST,
            ))
        }
    }
}

pub async fn add_folder_handler(
    path: String,
    config: Config,
) -> Result<impl warp::Reply, warp::Rejection> {
    match sanitize_path(&path, &config.root_folder_path) {
        Ok(folder_path) => match async_fs::create_dir_all(&folder_path).await {
            Ok(_) => {
                let response = ApiResponse {
                    success: true,
                    message: "Folder created successfully".to_string(),
                };
                Ok(warp::reply::with_status(
                    warp::reply::json(&response),
                    StatusCode::CREATED,
                ))
            }
            Err(_) => {
                let error = ErrorResponse {
                    error: "Failed to create folder".to_string(),
                };
                Ok(warp::reply::with_status(
                    warp::reply::json(&error),
                    StatusCode::INTERNAL_SERVER_ERROR,
                ))
            }
        },
        Err(err) => {
            let error = ErrorResponse {
                error: err.to_string(),
            };
            Ok(warp::reply::with_status(
                warp::reply::json(&error),
                StatusCode::BAD_REQUEST,
            ))
        }
    }
}
