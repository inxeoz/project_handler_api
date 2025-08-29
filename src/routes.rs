// routes.rs
use crate::config::Config;
use crate::handlers::*;
use crate::models::*;
use warp::Filter;

pub fn create_routes(
    config: Config,
) -> impl Filter<Extract = impl warp::Reply, Error = warp::Rejection> + Clone {
    let config_filter = warp::any().map(move || config.clone());

    let get_file = warp::path!("api" / "file" / String)
        .and(warp::get())
        .and(config_filter.clone())
        .and_then(get_file_handler);

    let get_folder = warp::path!("api" / "folder" / String)
        .and(warp::get())
        .and(config_filter.clone())
        .and_then(get_folder_handler);

    let get_root_folder = warp::path!("api" / "folder")
        .and(warp::get())
        .and(config_filter.clone())
        .and_then(|config| get_folder_handler(String::new(), config));

    let write_file = warp::path!("api" / "file" / String / "write")
        .and(warp::post())
        .and(warp::body::json::<WriteFileRequest>())
        .and(config_filter.clone())
        .and_then(write_file_handler);

    let rename_file = warp::path!("api" / "file" / String / "rename")
        .and(warp::put())
        .and(warp::body::json::<RenameRequest>())
        .and(config_filter.clone())
        .and_then(rename_file_handler);

    let rename_folder = warp::path!("api" / "folder" / String / "rename")
        .and(warp::put())
        .and(warp::body::json::<RenameRequest>())
        .and(config_filter.clone())
        .and_then(rename_folder_handler);

    let delete_file = warp::path!("api" / "file" / String)
        .and(warp::delete())
        .and(config_filter.clone())
        .and_then(delete_file_handler);

    let delete_folder = warp::path!("api" / "folder" / String)
        .and(warp::delete())
        .and(config_filter.clone())
        .and_then(delete_folder_handler);

    let add_file = warp::path!("api" / "file" / String)
        .and(warp::post())
        .and(config_filter.clone())
        .and_then(add_file_handler);

    let add_folder = warp::path!("api" / "folder" / String)
        .and(warp::post())
        .and(config_filter)
        .and_then(add_folder_handler);

    get_file
        .or(get_folder)
        .or(get_root_folder)
        .or(write_file)
        .or(rename_file)
        .or(rename_folder)
        .or(delete_file)
        .or(delete_folder)
        .or(add_file)
        .or(add_folder)
}
