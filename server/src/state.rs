//! What every handler shares: the FAQ, read once at start.

use std::sync::Arc;

use greeter_agent::faq::Faq;

/// The handlers' shared state; cheap to clone.
#[derive(Clone)]
pub struct AppState {
  pub faq: Arc<Faq>,
}
