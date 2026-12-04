//! The assembly point: every feature's routes under one router, plus `/health`.

use axum::Router;
use axum::routing::get;
use tower_http::cors::CorsLayer;
use tower_http::trace::TraceLayer;

use crate::features::faq;
use crate::state::AppState;

/// The server's routes over `state`.
pub fn app(state: AppState) -> Router {
  Router::new()
    .merge(faq::routes())
    .route(
      "/health",
      get(|| async { "ok" }),
    )
    .with_state(state)
    .layer(CorsLayer::permissive())
    .layer(TraceLayer::new_for_http())
}
