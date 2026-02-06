//! API error types

use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use serde::Serialize;
use thiserror::Error;

/// API error response
#[derive(Debug, Serialize)]
pub struct ErrorResponse {
    pub error: String,
    pub message: String,
    pub status: u16,
}

/// API error types
#[derive(Debug, Error)]
pub enum ApiError {
    #[error("Not found: {0}")]
    NotFound(String),

    #[error("Bad request: {0}")]
    BadRequest(String),

    #[error("Internal error: {0}")]
    Internal(String),

    #[error("Validation error: {0}")]
    Validation(String),

    #[error("Store error: {0}")]
    Store(#[from] anyhow::Error),
}

impl ApiError {
    pub fn status_code(&self) -> StatusCode {
        match self {
            ApiError::NotFound(_) => StatusCode::NOT_FOUND,
            ApiError::BadRequest(_) => StatusCode::BAD_REQUEST,
            ApiError::Validation(_) => StatusCode::UNPROCESSABLE_ENTITY,
            ApiError::Store(_) | ApiError::Internal(_) => StatusCode::INTERNAL_SERVER_ERROR,
        }
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let status = self.status_code();
        let error_response = ErrorResponse {
            error: status.to_string(),
            message: self.to_string(),
            status: status.as_u16(),
        };

        (status, Json(error_response)).into_response()
    }
}

/// Result type for API handlers
pub type ApiResult<T> = Result<T, ApiError>;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_api_error_not_found() {
        let error = ApiError::NotFound("test".to_string());
        assert_eq!(error.status_code(), StatusCode::NOT_FOUND);
        assert_eq!(error.to_string(), "Not found: test");
    }

    #[test]
    fn test_api_error_bad_request() {
        let error = ApiError::BadRequest("invalid input".to_string());
        assert_eq!(error.status_code(), StatusCode::BAD_REQUEST);
        assert_eq!(error.to_string(), "Bad request: invalid input");
    }

    #[test]
    fn test_api_error_internal() {
        let error = ApiError::Internal("something broke".to_string());
        assert_eq!(error.status_code(), StatusCode::INTERNAL_SERVER_ERROR);
        assert_eq!(error.to_string(), "Internal error: something broke");
    }

    #[test]
    fn test_api_error_validation() {
        let error = ApiError::Validation("validation failed".to_string());
        assert_eq!(error.status_code(), StatusCode::UNPROCESSABLE_ENTITY);
        assert_eq!(error.to_string(), "Validation error: validation failed");
    }

    #[test]
    fn test_api_error_store() {
        let anyhow_error = anyhow::anyhow!("store error");
        let error = ApiError::Store(anyhow_error);
        assert_eq!(error.status_code(), StatusCode::INTERNAL_SERVER_ERROR);
        assert!(error.to_string().contains("store error"));
    }

    #[test]
    fn test_error_response_serialization() {
        let error = ApiError::NotFound("test resource".to_string());
        let status = error.status_code();
        let error_response = ErrorResponse {
            error: status.to_string(),
            message: error.to_string(),
            status: status.as_u16(),
        };

        let json = serde_json::to_string(&error_response).unwrap();
        assert!(json.contains("\"error\":\"404 Not Found\""));
        assert!(json.contains("\"message\":\"Not found: test resource\""));
        assert!(json.contains("\"status\":404"));
    }

    #[test]
    fn test_error_response_from_api_error() {
        let error = ApiError::BadRequest("bad input".to_string());

        // Test IntoResponse implementation
        let response = error.into_response();
        let status = response.status();

        assert_eq!(status, StatusCode::BAD_REQUEST);
    }

    #[test]
    fn test_all_error_status_codes() {
        assert_eq!(
            ApiError::NotFound("test".to_string()).status_code(),
            StatusCode::NOT_FOUND
        );
        assert_eq!(
            ApiError::BadRequest("test".to_string()).status_code(),
            StatusCode::BAD_REQUEST
        );
        assert_eq!(
            ApiError::Validation("test".to_string()).status_code(),
            StatusCode::UNPROCESSABLE_ENTITY
        );
        assert_eq!(
            ApiError::Internal("test".to_string()).status_code(),
            StatusCode::INTERNAL_SERVER_ERROR
        );
        assert_eq!(
            ApiError::Store(anyhow::anyhow!("test")).status_code(),
            StatusCode::INTERNAL_SERVER_ERROR
        );
    }
}

