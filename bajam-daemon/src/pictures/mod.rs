pub mod create;
pub mod delete;
pub mod display;
pub mod error;

pub const UPLOAD_DIR_PATH: &str = "./uploads";

use axum::Router;

use crate::state::AppState;

/// Routes behind the auth middleware (applied by the caller).
pub fn protected_routes() -> Router<AppState> {
    Router::new()
        .merge(create::routes())
        .merge(display::routes())
        .merge(delete::routes())
}
