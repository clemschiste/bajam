use axum::http::StatusCode;

#[derive(Debug, PartialEq)]
pub enum PicServiceError {
    PayloadLimit,
    SizeLimit,
    NotFound,
    NotAnImage(String),
    Internal(String),
}

impl From<sqlx::Error> for PicServiceError {
    fn from(e: sqlx::Error) -> Self {
        eprintln!("Database error {e}");
        Self::Internal(format!("Database error : {e}"))
    }
}

impl From<std::io::Error> for PicServiceError {
    fn from(e: std::io::Error) -> Self {
        eprintln!("Server error {e}");
        Self::Internal(format!("Server error : {e}"))
    }
}

pub fn to_http(e: PicServiceError) -> (StatusCode, String) {
    match e {
        PicServiceError::PayloadLimit => (StatusCode::PAYLOAD_TOO_LARGE, "Image too large.".into()),
        PicServiceError::SizeLimit => (StatusCode::BAD_REQUEST, "Image too large.".into()),
        PicServiceError::NotFound => (StatusCode::NOT_FOUND, "Not found.".into()),
        PicServiceError::NotAnImage(m) => (StatusCode::BAD_REQUEST, m),
        PicServiceError::Internal(m) => (StatusCode::INTERNAL_SERVER_ERROR, m),
    }
}
