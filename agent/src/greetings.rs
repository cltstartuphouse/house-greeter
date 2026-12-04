//! The greeting lines, taken in turn. Everyone gets the same ones: no names.

use std::fs;
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};

const FALLBACK: &str = "Welcome to CLT Startup House!";

pub struct Greetings {
  lines: Vec<String>,
  next: AtomicUsize,
}

impl Greetings {
  /// One greeting per line; blank lines and lines starting with # are skipped.
  pub fn parse(text: &str) -> Greetings {
    let mut lines: Vec<String> = text
      .lines()
      .map(str::trim)
      .filter(|l| !l.is_empty() && !l.starts_with('#'))
      .map(String::from)
      .collect();
    if lines.is_empty() {
      lines.push(FALLBACK.to_string());
    }
    Greetings {
      lines,
      next: AtomicUsize::new(0),
    }
  }

  /// Reads `<docs>/greetings.txt`, or falls back to one built-in greeting.
  pub fn load(docs: &Path) -> Greetings {
    Greetings::parse(&fs::read_to_string(docs.join("greetings.txt")).unwrap_or_default())
  }

  /// The next greeting, going round the list. Safe to call from many requests at once.
  pub fn next(&self) -> &str {
    let i = self
      .next
      .fetch_add(1, Ordering::Relaxed);
    &self.lines[i % self.lines.len()]
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn takes_turns_and_skips_comments() {
    let g = Greetings::parse("# comment\nHello\n\nHi there\n");
    assert_eq!(g.next(), "Hello");
    assert_eq!(g.next(), "Hi there");
    assert_eq!(g.next(), "Hello");
  }

  #[test]
  fn falls_back_when_empty() {
    assert_eq!(
      Greetings::parse("# only comments\n").next(),
      FALLBACK
    );
  }
}
