use axum::{
    extract::Path,
    http::{header, StatusCode},
    response::Response// create via jsone,
};
use crate::pictures::UPLOAD_DIR_PATH;

pub async fn get_picture(
    Path(upload_id): Path<String>,
) -> Result<Response, StatusCode> {
    let path = format!("{}/{}.jpg", UPLOAD_DIR_PATH, upload_id);

    let data = tokio::fs::read(&path)
        .await
        .map_err(|e| {
            println!("Erreur lecture picture : {}", e);
            StatusCode::NOT_FOUND
        })?;

    println!("picture trouvée : {} octets", data.len());

    Response::builder()
        .header(header::CONTENT_TYPE, "image/jpeg")
        .body(data.into())
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)
}

