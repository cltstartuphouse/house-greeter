//! The FAQ: ask it a question (`POST /ask`), or list what it knows (`GET /faq`).
//!
//! `GET /faq` lists only the questions. The answers can be private (the wifi password lives in
//! faq.local.md), so they come one at a time, to someone who asks.

use axum::extract::State;
use axum::routing::{get, post};
use axum::{Json, Router};
use greeter_agent::faq::NO_ANSWER;

use crate::error::ApiError;
use crate::state::AppState;
use crate::wire::{Answer, Ask};

/// The routes.
pub fn routes() -> Router<AppState> {
  Router::new()
    .route("/ask", post(ask))
    .route("/faq", get(questions))
}

async fn ask(
  State(state): State<AppState>,
  Json(ask): Json<Ask>,
) -> Result<Json<Answer>, ApiError> {
  let question = ask.question.trim();
  if question.is_empty() {
    return Err(ApiError::Invalid(
      "the question is blank".to_string(),
    ));
  }
  let answer = match state.faq.answer(question) {
    Some(entry) => Answer {
      answer: entry.answer.clone(),
      matched: Some(entry.question.clone()),
    },
    None => Answer {
      answer: NO_ANSWER.to_string(),
      matched: None,
    },
  };
  Ok(Json(answer))
}

async fn questions(State(state): State<AppState>) -> Json<Vec<String>> {
  Json(
    state
      .faq
      .entries()
      .iter()
      .map(|entry| entry.question.clone())
      .collect(),
  )
}

#[cfg(test)]
mod tests {
  use std::sync::Arc;

  use axum::body::Body;
  use axum::http::{Request, StatusCode, header};
  use greeter_agent::faq::Faq;
  use tower::ServiceExt as _;

  use crate::state::AppState;
  use crate::wire::Answer;

  const SAMPLE: &str =
    "## Where do I park?\n\nBehind the house.\n\n## What's the wifi?\n\nAsk a host.\n";

  fn app() -> axum::Router {
    crate::app(AppState {
      faq: Arc::new(Faq::parse(SAMPLE)),
    })
  }

  async fn send(request: Request<Body>) -> (StatusCode, Vec<u8>) {
    let response = app()
      .oneshot(request)
      .await
      .unwrap();
    let status = response.status();
    let body = axum::body::to_bytes(
      response.into_body(),
      usize::MAX,
    )
    .await
    .unwrap();
    (status, body.to_vec())
  }

  fn ask(json: &str) -> Request<Body> {
    Request::post("/ask")
      .header(
        header::CONTENT_TYPE,
        "application/json",
      )
      .body(Body::from(json.to_string()))
      .unwrap()
  }

  #[tokio::test]
  async fn answers_a_question() {
    let (status, body) = send(ask(
      r#"{"question":"can I park here?"}"#,
    ))
    .await;
    assert_eq!(status, StatusCode::OK);
    let answer: Answer = serde_json::from_slice(&body).unwrap();
    assert_eq!(
      answer.answer,
      "Behind the house."
    );
    assert_eq!(
      answer.matched.as_deref(),
      Some("Where do I park?")
    );
  }

  #[tokio::test]
  async fn says_so_when_nothing_matches() {
    let (status, body) = send(ask(
      r#"{"question":"meaning of life"}"#,
    ))
    .await;
    assert_eq!(status, StatusCode::OK);
    let answer: Answer = serde_json::from_slice(&body).unwrap();
    assert_eq!(answer.matched, None);
  }

  #[tokio::test]
  async fn refuses_a_blank_question() {
    let (status, _) = send(ask(r#"{"question":"  "}"#)).await;
    assert_eq!(
      status,
      StatusCode::UNPROCESSABLE_ENTITY
    );
  }

  #[tokio::test]
  async fn lists_questions_without_answers() {
    let (status, body) = send(
      Request::get("/faq")
        .body(Body::empty())
        .unwrap(),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let questions: Vec<String> = serde_json::from_slice(&body).unwrap();
    assert_eq!(
      questions,
      ["Where do I park?", "What's the wifi?"]
    );
    assert!(
      !String::from_utf8(body)
        .unwrap()
        .contains("Ask a host")
    );
  }

  #[tokio::test]
  async fn health_is_ok() {
    let (status, body) = send(
      Request::get("/health")
        .body(Body::empty())
        .unwrap(),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body, b"ok");
  }
}
