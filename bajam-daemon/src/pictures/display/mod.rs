pub mod handler;
mod queries;
pub mod service;

use crate::routes::paths;
use axum::routing::get;
use axum::Router;

use crate::state::AppState;
pub fn routes() -> Router<AppState> {
    Router::new().route(paths::PICTURE, get(handler::get_picture))
}
