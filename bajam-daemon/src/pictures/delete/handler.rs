use crate::auth::middleware::AuthContext;
use crate::pictures::delete::service::{remove_from_server,remove_picture_id};
use crate::pictures::error::to_http;
use crate::state::AppState;

use axum::Extension;
use axum::{
    extract::{Path, State},
    http::StatusCode,
};
pub async fn delete_picture(
    State(state): State<AppState>,
    Path(picture_id): Path<String>,
    Extension(auth_context): Extension<AuthContext>,
) -> Result<StatusCode, (StatusCode, String)> {

    remove_picture_id(&state.db, picture_id.clone(), auth_context.user_id).await.map_err(to_http)?;
    remove_from_server(picture_id).await.map_err(to_http)?;

    Ok(StatusCode::NO_CONTENT)
}
