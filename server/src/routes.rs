//! The assembly point: every feature's routes under one router, plus `/health`.

use axum::Router;
use axum::routing::get;
use tower_http::cors::CorsLayer;
use tower_http::trace::TraceLayer;

use crate::features::{faq, web};
use crate::state::AppState;

/// The server's routes over `state`.
pub fn app(state: AppState) -> Router {
  Router::new()
    .merge(web::routes())
    .merge(faq::routes())
    .route(
      "/health",
      get(|| async { "ok" }),
    )
    .with_state(state)
    .layer(CorsLayer::permissive())
    .layer(TraceLayer::new_for_http())
}

/// The app over `faq` (markdown) and two greetings, for the routes' tests.
#[cfg(test)]
pub(crate) fn test_app(faq: &str) -> Router {
  use std::sync::Arc;

  use greeter_agent::faq::Faq;
  use greeter_agent::greetings::Greetings;

  app(AppState {
    faq: Arc::new(Faq::parse(faq)),
    greetings: Arc::new(Greetings::parse(
      "Hello!\nHi there!\n",
    )),
  })
}
