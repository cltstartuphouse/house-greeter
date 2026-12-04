//! The one error type handlers return: every way a request can fail, each with its status code,
//! answered as `{ "error": "…" }`.

use axum::Json;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};

use crate::wire::ErrorBody;

/// Every way a request can fail, each with its status code.
#[derive(Debug, thiserror::Error)]
pub enum ApiError {
  /// The request body is invalid.
  #[error("{0}")]
  Invalid(String),
}

impl IntoResponse for ApiError {
  fn into_response(self) -> Response {
    let status = match self {
      ApiError::Invalid(_) => StatusCode::UNPROCESSABLE_ENTITY,
    };
    (
      status,
      Json(ErrorBody {
        error: self.to_string(),
      }),
    )
      .into_response()
  }
}
