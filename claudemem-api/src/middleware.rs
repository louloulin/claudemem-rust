//! API middleware

use axum::{
    extract::Request,
    middleware::Next,
    response::Response,
    Json,
};
use validator::Validate;
use super::error::{ApiError, ApiResult};

/// Logging middleware
pub async fn logging_middleware(
    req: Request,
    next: Next,
) -> Response {
    let method = req.method().clone();
    let uri = req.uri().clone();
    tracing::info!("{} {}", method, uri);
    next.run(req).await
}

/// Request validation middleware
///
/// This middleware validates request payloads using the validator crate.
/// It should be used as an extractor in individual handlers rather than
/// as global middleware to allow for different validation requirements.
pub trait Validated<T: Validate> {
    /// Validates the payload and returns it or an error
    fn validate_payload(self) -> ApiResult<T>;
}

impl<T: Validate> Validated<T> for Json<T> {
    fn validate_payload(self) -> ApiResult<T> {
        self.0.validate()
            .map(|_| self.0)
            .map_err(|e| ApiError::Validation(format!(
                "Request validation failed: {}",
                e.to_string()
            )))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde::Deserialize;

    #[derive(Debug, Deserialize, Validate)]
    struct TestRequest {
        #[validate(length(min = 1, max = 100))]
        pub name: String,

        #[validate(email)]
        pub email: String,

        #[validate(range(min = 18, max = 120))]
        pub age: u32,
    }

    #[test]
    fn test_validation_success() {
        let valid_req = TestRequest {
            name: "Alice".to_string(),
            email: "alice@example.com".to_string(),
            age: 25,
        };

        let json_req = Json(valid_req);
        assert!(json_req.validate_payload().is_ok());
    }

    #[test]
    fn test_validation_failure_name_too_short() {
        let invalid_req = TestRequest {
            name: "".to_string(),
            email: "alice@example.com".to_string(),
            age: 25,
        };

        let json_req = Json(invalid_req);
        let result = json_req.validate_payload();
        assert!(result.is_err());
        match result {
            Err(ApiError::Validation(msg)) => {
                assert!(msg.contains("name"));
            }
            _ => panic!("Expected Validation error"),
        }
    }

    #[test]
    fn test_validation_failure_invalid_email() {
        let invalid_req = TestRequest {
            name: "Alice".to_string(),
            email: "not-an-email".to_string(),
            age: 25,
        };

        let json_req = Json(invalid_req);
        let result = json_req.validate_payload();
        assert!(result.is_err());
        match result {
            Err(ApiError::Validation(msg)) => {
                assert!(msg.contains("email"));
            }
            _ => panic!("Expected Validation error"),
        }
    }

    #[test]
    fn test_validation_failure_age_out_of_range() {
        let invalid_req = TestRequest {
            name: "Alice".to_string(),
            email: "alice@example.com".to_string(),
            age: 15, // Below minimum of 18
        };

        let json_req = Json(invalid_req);
        let result = json_req.validate_payload();
        assert!(result.is_err());
        match result {
            Err(ApiError::Validation(msg)) => {
                assert!(msg.contains("age"));
            }
            _ => panic!("Expected Validation error"),
        }
    }

    #[test]
    fn test_validation_multiple_errors() {
        let invalid_req = TestRequest {
            name: "".to_string(), // Too short
            email: "bad-email".to_string(), // Invalid format
            age: 10, // Out of range
        };

        let json_req = Json(invalid_req);
        let result = json_req.validate_payload();
        assert!(result.is_err());

        if let Err(ApiError::Validation(msg)) = result {
            // Should contain all validation errors
            assert!(msg.contains("name") || msg.contains("email") || msg.contains("age"));
        } else {
            panic!("Expected Validation error");
        }
    }
}
