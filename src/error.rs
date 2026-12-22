use axum::{http::StatusCode, response::{IntoResponse, Response},Json};
use serde::{Serialize,Deserialize};
use tracing_subscriber::field::display::Messages;

#[derive(Debug, Deserialize)]
pub enum AppError{
    BadRequest(String),
    NotFound(String),
    InternalServerError(String)
}

#[derive(Serialize)]
struct ErrorResponse{
    success:bool,
    messages: String
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, message) = match self {
            AppError::BadRequest(message) => (StatusCode::BAD_REQUEST, message),
            AppError::NotFound(message) => (StatusCode::NOT_FOUND, message),
            AppError::InternalServerError(message) => (StatusCode::INTERNAL_SERVER_ERROR, message),
        };
        let body = ErrorResponse{
            success: false,
            messages: message.to_string()
        };
        (status, Json(body)).into_response()
    }
}