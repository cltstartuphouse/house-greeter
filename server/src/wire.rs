//! What crosses the wire, as JSON: the API's answers and the bodies it accepts.

use serde::{Deserialize, Serialize};

/// A question to answer (`POST /ask`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Ask {
  /// The question, in plain words; refused when blank.
  pub question: String,
}

/// The answer to an `Ask`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Answer {
  /// What the greeter says.
  pub answer: String,
  /// The FAQ question it matched, or None when nothing matched.
  pub matched: Option<String>,
}

/// The body of every error answer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ErrorBody {
  /// What went wrong, in words a person can read.
  pub error: String,
}
