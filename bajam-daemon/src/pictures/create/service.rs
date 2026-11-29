use axum::body::Bytes;
use sqlx::SqlitePool;
use image::ImageReader;
use std::io::Cursor;
use crate::pictures::UPLOAD_DIR_PATH;

use crate::pictures::{create::{queries::sql_insert_picture}, error::PicServiceError};

pub async fn insert_picture_id(db: &SqlitePool, picture_id: String, user_id: i64) -> Result<(), PicServiceError> {
  sql_insert_picture(db, picture_id, user_id)
    .await.map_err(|e| PicServiceError::Internal(e.to_string()))?;

  Ok(())
}

pub async fn write_to_server(body: &Bytes, picture_id: &str) -> Result<(), PicServiceError> {
    tokio::fs::create_dir_all(UPLOAD_DIR_PATH)
        .await
        .map_err(|e| PicServiceError::Internal(e.to_string()))?;

    let picture_path = format!("{}/{}.jpg", UPLOAD_DIR_PATH, picture_id);
    tokio::fs::write(&picture_path, &body)
        .await
        .map_err(|e| PicServiceError::Internal(e.to_string()))?;

    Ok(())
}

// Should be a converter later
pub async fn check_picture(body: &Bytes) -> Result<(), PicServiceError> {
    // Size limit
    if body.len() > 10 * 1024 * 1024 {
        return Err(PicServiceError::PayloadLimit);
    }

    // Check type of input
    let image = ImageReader::new(Cursor::new(&body))
        .with_guessed_format()
        .map_err(|e| PicServiceError::NotAnImage(e.to_string()))?
        .decode()
        .map_err(|e| PicServiceError::NotAnImage(e.to_string()))?;

    // Check image size
    if image.width() > 4096 || image.height() > 4096 {
        return Err(PicServiceError::SizeLimit);
    }

    Ok(())
}
