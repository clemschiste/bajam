use sqlx::SqlitePool;

pub async fn sql_insert_picture(db: &SqlitePool, picture_id: String, user_id: i64) -> Result<(), sqlx::Error> {
    sqlx::query("
        INSERT INTO pictures (picture_id)
        SELECT ?
        WHERE EXISTS (
            SELECT 1
            FROM heartbeats
            WHERE heartbeats.picture_id = ?
            AND heartbeats.user_id = ?
        )
        ")
        .bind(&picture_id)
        .bind(picture_id)
        .bind(user_id)
        .execute(db)
        .await?;

    Ok(())
}
