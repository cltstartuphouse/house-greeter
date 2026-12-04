//! The server's settings, from the environment, each with a default that works out of the box.

use std::net::SocketAddr;
use std::path::PathBuf;

use greeter_agent::DEFAULT_DOCS_DIR;

/// The server's settings.
#[derive(Debug, Clone)]
pub struct Config {
  /// Where to listen: `GREETER_ADDR`, default `127.0.0.1:8080`.
  /// Use `0.0.0.0:8080` to reach it from other machines on the network.
  pub addr: SocketAddr,
  /// Where the FAQ lives: `GREETER_DOCS`, default the repo's docs/ folder.
  pub docs: PathBuf,
}

impl Config {
  /// Reads the settings from the environment. Unset or unreadable values take their defaults.
  pub fn from_env() -> Config {
    let addr = std::env::var("GREETER_ADDR")
      .ok()
      .and_then(|value| value.parse().ok())
      .unwrap_or_else(|| SocketAddr::from(([127, 0, 0, 1], 8080)));
    let docs = std::env::var("GREETER_DOCS").map_or_else(
      |_| PathBuf::from(DEFAULT_DOCS_DIR),
      PathBuf::from,
    );
    Config {
      addr,
      docs,
    }
  }
}
