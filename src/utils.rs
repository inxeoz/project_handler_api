// utils.rs
use std::path::{Path, PathBuf};

pub fn sanitize_path(path: &str, base_path: &str) -> Result<PathBuf, &'static str> {
    let path = Path::new(path);

    // Prevent path traversal attacks
    if path
        .components()
        .any(|comp| matches!(comp, std::path::Component::ParentDir))
    {
        return Err("Path traversal not allowed");
    }

    // Create absolute path relative to base directory
    let base_dir = Path::new(base_path);
    let full_path = base_dir.join(path);

    Ok(full_path)
}
