use crate::auth::middleware::AuthContext;
use crate::pictures::create::service::{check_picture, insert_picture_id, write_to_server};
use crate::pictures::error::to_http;
use crate::state::AppState;

use axum::Extension;
use axum::{
    body::Bytes,
};
use axum::{
    extract::{Path, State},
    http::StatusCode,
};

pub async fn post_picture(
    State(state): State<AppState>,
    Path(picture_id): Path<String>,
    Extension(auth_context): Extension<AuthContext>,
    body: Bytes
) -> Result<StatusCode, (StatusCode, String)> {

    // check image validity
    check_picture(&body).await.map_err(to_http)?;

    // write picture in the server directory
    write_to_server(&body, picture_id.as_ref()).await.map_err(to_http)?;

    // Enregistre l'upload pour que les heartbeats puissent le référencer (FK)
    insert_picture_id(&state.db, picture_id, auth_context.user_id).await.map_err(to_http)?;

    println!("Received {} bytes", body.len());

    Ok(StatusCode::NO_CONTENT)

}
