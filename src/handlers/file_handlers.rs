// handlers/file_handlers.rs
use crate::config::Config;
use crate::models::*;
use crate::utils::sanitize_path;
use tokio::fs as async_fs;
use warp::http::StatusCode;

pub async fn get_file_handler(path: String, config: Config) -> Result<impl warp::Reply, warp::Rejection> {
    match sanitize_path(&path, &config.root_folder_path) {
        Ok(file_path) => match async_fs::read_to_string(&file_path).await {
            Ok(content) => {
                let metadata = async_fs::metadata(&file_path).await;
                let size = metadata.map(|m| m.len()).unwrap_or(0);

                let response = FileResponse {
                    name: file_path
                        .file_name()
                        .unwrap_or_default()
                        .to_string_lossy()
                        .to_string(),
                    content,
                    size,
                };
                Ok(warp::reply::with_status(
                    warp::reply::json(&response),
                    StatusCode::OK,
                ))
            }
            Err(_) => {
                let error = ErrorResponse {
                    error: "File not found or cannot be read".to_string(),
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

pub async fn write_file_handler(
    path: String,
    request: WriteFileRequest,
    config: Config,
) -> Result<impl warp::Reply, warp::Rejection> {
    match sanitize_path(&path, &config.root_folder_path) {
        Ok(file_path) => {
            // Create parent directories if they don't exist
            if let Some(parent) = file_path.parent() {
                let _ = async_fs::create_dir_all(parent).await;
            }

            match async_fs::write(&file_path, &request.content).await {
                Ok(_) => {
                    let response = ApiResponse {
                        success: true,
                        message: "File written successfully".to_string(),
                    };
                    Ok(warp::reply::with_status(
                        warp::reply::json(&response),
                        StatusCode::OK,
                    ))
                }
                Err(_) => {
                    let error = ErrorResponse {
                        error: "Failed to write file".to_string(),
                    };
                    Ok(warp::reply::with_status(
                        warp::reply::json(&error),
                        StatusCode::INTERNAL_SERVER_ERROR,
                    ))
                }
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

pub async fn rename_file_handler(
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
                            message: "File renamed successfully".to_string(),
                        };
                        Ok(warp::reply::with_status(
                            warp::reply::json(&response),
                            StatusCode::OK,
                        ))
                    }
                    Err(_) => {
                        let error = ErrorResponse {
                            error: "Failed to rename file".to_string(),
                        };
                        Ok(warp::reply::with_status(
                            warp::reply::json(&error),
                            StatusCode::INTERNAL_SERVER_ERROR,
                        ))
                    }
                }
            } else {
                let error = ErrorResponse {
                    error: "Invalid file path".to_string(),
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

pub async fn delete_file_handler(path: String, config: Config) -> Result<impl warp::Reply, warp::Rejection> {
    match sanitize_path(&path, &config.root_folder_path) {
        Ok(file_path) => match async_fs::remove_file(&file_path).await {
            Ok(_) => {
                let response = ApiResponse {
                    success: true,
                    message: "File deleted successfully".to_string(),
                };
                Ok(warp::reply::with_status(
                    warp::reply::json(&response),
                    StatusCode::OK,
                ))
            }
            Err(_) => {
                let error = ErrorResponse {
                    error: "Failed to delete file or file not found".to_string(),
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

pub async fn add_file_handler(path: String, config: Config) -> Result<impl warp::Reply, warp::Rejection> {
    match sanitize_path(&path, &config.root_folder_path) {
        Ok(file_path) => {
            // Create parent directories if they don't exist
            if let Some(parent) = file_path.parent() {
                let _ = async_fs::create_dir_all(parent).await;
            }

            // Create empty file if it doesn't exist
            if !file_path.exists() {
                match async_fs::write(&file_path, "").await {
                    Ok(_) => {
                        let response = ApiResponse {
                            success: true,
                            message: "File created successfully".to_string(),
                        };
                        Ok(warp::reply::with_status(
                            warp::reply::json(&response),
                            StatusCode::CREATED,
                        ))
                    }
                    Err(_) => {
                        let error = ErrorResponse {
                            error: "Failed to create file".to_string(),
                        };
                        Ok(warp::reply::with_status(
                            warp::reply::json(&error),
                            StatusCode::INTERNAL_SERVER_ERROR,
                        ))
                    }
                }
            } else {
                let error = ErrorResponse {
                    error: "File already exists".to_string(),
                };
                Ok(warp::reply::with_status(
                    warp::reply::json(&error),
                    StatusCode::CONFLICT,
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
