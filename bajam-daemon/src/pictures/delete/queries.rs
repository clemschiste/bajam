use sqlx::SqlitePool;

pub async fn sql_delete_picture(db: &SqlitePool, picture_id: String, user_id: i64) -> Result<bool, sqlx::Error> {
    let result = sqlx::query("
      DELETE FROM pictures
      WHERE picture_id = ?
        AND EXISTS (
          SELECT 1
          FROM heartbeats
          WHERE heartbeats.picture_id = pictures.picture_id
          AND heartbeats.user_id = ?
      ")
        .bind(picture_id)
        .bind(user_id)
        .execute(db)
        .await?;

    Ok(result.rows_affected() > 0)
}
