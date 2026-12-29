//! Loopback preview adapter. No database or camera is involved.

mod input;

use axum::{
    Json, Router,
    extract::{DefaultBodyLimit, rejection::JsonRejection},
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::{get, post},
};
use serde::Serialize;

use serde_json::value::RawValue;

use crate::domain::assess;

pub const MAX_BODY: usize = 16 * 1024;

#[derive(Serialize)]
struct ErrorBody {
    code: &'static str,
}

fn error(status: StatusCode, code: &'static str) -> Response {
    (status, Json(ErrorBody { code })).into_response()
}

// Do not reflect raw label text or the parser's internal error message.
fn rejection(error_input: JsonRejection) -> Response {
    let status = error_input.status();
    let code = match status {
        StatusCode::UNSUPPORTED_MEDIA_TYPE => "unsupported_media_type",
        StatusCode::PAYLOAD_TOO_LARGE => "body_too_large",
        StatusCode::UNPROCESSABLE_ENTITY => "invalid_input",
        StatusCode::BAD_REQUEST => "invalid_json",
        _ => "request_error",
    };
    error(status, code)
}

// Validate syntax first so a well-formed fourth frame is a schema error (422).
async fn preview(body: Result<Json<Box<RawValue>>, JsonRejection>) -> Response {
    let Json(raw) = match body {
        Ok(input) => input,
        Err(err) => return rejection(err),
    };

    let Ok(inspection) = input::parse(&raw) else {
        return error(StatusCode::UNPROCESSABLE_ENTITY, "invalid_input");
    };
    match assess(inspection) {
        Ok(result) => Json(result).into_response(),
        Err(err) => (StatusCode::UNPROCESSABLE_ENTITY, Json(err)).into_response(),
    }
}

pub fn router() -> Router {
    Router::new()
        .route("/healthz", get(|| async { StatusCode::NO_CONTENT }))
        .route("/v1/assessments", post(preview))
        .layer(DefaultBodyLimit::max(MAX_BODY))
        .fallback(|| async { error(StatusCode::NOT_FOUND, "not_found") })
        .method_not_allowed_fallback(|| async {
            error(StatusCode::METHOD_NOT_ALLOWED, "method_not_allowed")
        })
}
