use axum::{http::StatusCode, response::IntoResponse};

pub struct AppError;

impl From<mongodb::error::Error> for AppError {
    fn from(_err: mongodb::error::Error) -> Self {
        Self
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> axum::response::Response {
        StatusCode::INTERNAL_SERVER_ERROR.into_response()
    }
}
