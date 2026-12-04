//! The greeter's shared pieces: the FAQ and the board's protocol.
//! The agent binary (src/main.rs) and the server (../server) both use them.

pub mod faq;
pub mod protocol;

/// The repo's docs/ folder, where the FAQ and greetings live by default.
pub const DEFAULT_DOCS_DIR: &str = concat!(
  env!("CARGO_MANIFEST_DIR"),
  "/../docs"
);
