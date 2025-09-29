use axum::{
    Router, routing::post,
    extract::Multipart,
    response::Json,
};
use uuid::Uuid;
use std::{fs, path::Path};

pub fn router() -> Router {
    Router::new().route("/upload", post(upload_image))
}

async fn upload_image(mut multipart: Multipart) -> Json<serde_json::Value> {
    let mut saved_path = None;

    while let Some(field) = multipart.next_field().await.unwrap() {
        let file_name = format!("{}.png", Uuid::new_v4());
        let data = field.bytes().await.unwrap();

        let out_path = Path::new("images").join(&file_name);
        fs::create_dir_all("images").unwrap();
        fs::write(&out_path, &data).unwrap();

        saved_path = Some(file_name);
    }

    Json(serde_json::json!({
        "status": "success",
        "file": saved_path
    }))
}
