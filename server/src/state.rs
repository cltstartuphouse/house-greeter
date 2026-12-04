//! What every handler shares: the FAQ and the greetings, read once at start.

use std::sync::Arc;

use greeter_agent::faq::Faq;
use greeter_agent::greetings::Greetings;

/// The handlers' shared state; cheap to clone.
#[derive(Clone)]
pub struct AppState {
  pub faq: Arc<Faq>,
  pub greetings: Arc<Greetings>,
}
