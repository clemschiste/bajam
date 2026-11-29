use sqlx::SqlitePool;
use crate::pictures::UPLOAD_DIR_PATH;

use crate::{pictures::{delete::queries::sql_delete_picture, error::PicServiceError}};

pub async fn remove_picture_id(db: &SqlitePool, picture_id: String, user_id: i64) -> Result<(), PicServiceError> {
  match sql_delete_picture(db, picture_id, user_id).await {
    Ok(true) => Ok(()),
    Ok(false) => Err(PicServiceError::NotFound),
    Err(e) => Err(PicServiceError::Internal(e.to_string()))
  }
}

pub async fn remove_from_server(picture_id: String) -> Result<(), PicServiceError> {
    let picture_path = format!("{}/{}.jpg", UPLOAD_DIR_PATH, picture_id);
    tokio::fs::remove_file(&picture_path)
        .await
        .map_err(|e| PicServiceError::Internal(e.to_string()))?;

    Ok(())
}
