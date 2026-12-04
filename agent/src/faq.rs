//! Answers questions from the FAQ markdown file.
//!
//! Each `## Heading` is a question and the text under it is the answer.
//! Matching is deliberately simple: the entry whose heading shares the most
//! words with the question wins. Swap this out for something smarter later
//! (issue #4).

use std::path::{Path, PathBuf};

/// What the greeter says when nothing in the FAQ matches.
pub const NO_ANSWER: &str = "I don't know that one yet. Find a host and they'll help you out.";

/// The FAQ to read from `docs`: the private faq.local.md when it's there, else the example.
pub fn default_path(docs: &Path) -> PathBuf {
  let local = docs.join("faq.local.md");
  if local.exists() { local } else { docs.join("faq.example.md") }
}

pub struct Entry {
  pub question: String,
  pub answer: String,
}

pub struct Faq {
  entries: Vec<Entry>,
}

/// Words too common to tell questions apart.
const STOP_WORDS: &[&str] = &[
  "the", "and", "what", "whats", "where", "wheres", "who", "how", "is", "are", "do", "does", "can",
  "for", "with", "about", "you", "your", "there", "this", "that", "get", "find",
];

fn words(text: &str) -> Vec<String> {
  text
    .to_lowercase()
    .split(|c: char| !c.is_alphanumeric() && c != '\'')
    .map(|w| w.replace('\'', ""))
    .filter(|w| w.len() >= 2 && !STOP_WORDS.contains(&w.as_str()))
    .collect()
}

impl Faq {
  pub fn parse(markdown: &str) -> Faq {
    let mut entries: Vec<Entry> = Vec::new();
    for line in markdown.lines() {
      if let Some(heading) = line.strip_prefix("## ") {
        entries.push(Entry {
          question: heading.trim().to_string(),
          answer: String::new(),
        });
      } else if let Some(entry) = entries.last_mut() {
        entry.answer.push_str(line);
        entry.answer.push('\n');
      }
    }
    for entry in &mut entries {
      entry.answer = entry
        .answer
        .trim()
        .to_string();
    }
    Faq {
      entries,
    }
  }

  pub fn len(&self) -> usize {
    self.entries.len()
  }

  pub fn is_empty(&self) -> bool {
    self.entries.is_empty()
  }

  pub fn entries(&self) -> &[Entry] {
    &self.entries
  }

  /// The best-matching entry, or None if nothing shares a word with the question.
  pub fn answer(&self, question: &str) -> Option<&Entry> {
    let asked = words(question);
    self
      .entries
      .iter()
      .map(|entry| {
        let heading = words(&entry.question);
        let score = asked
          .iter()
          .filter(|w| heading.contains(w))
          .count();
        (score, entry)
      })
      .filter(|(score, _)| *score > 0)
      .max_by_key(|(score, _)| *score)
      .map(|(_, entry)| entry)
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  const SAMPLE: &str = "# FAQ\n\nIntro text.\n\n## What's the wifi?\n\nAsk a host.\n\n## Where do I park?\n\nBehind the house.\n\n## Where's the coffee?\n\nKitchen.\n";

  #[test]
  fn parses_sections() {
    let faq = Faq::parse(SAMPLE);
    assert_eq!(faq.len(), 3);
  }

  #[test]
  fn matches_on_shared_words() {
    let faq = Faq::parse(SAMPLE);
    assert_eq!(
      faq
        .answer("wifi password?")
        .unwrap()
        .answer,
      "Ask a host."
    );
    assert_eq!(
      faq
        .answer("can I park here")
        .unwrap()
        .answer,
      "Behind the house."
    );
    assert_eq!(
      faq
        .answer("Is there COFFEE")
        .unwrap()
        .answer,
      "Kitchen."
    );
  }

  #[test]
  fn no_match_returns_none() {
    let faq = Faq::parse(SAMPLE);
    assert!(
      faq
        .answer("what is the meaning of life")
        .is_none()
    );
  }
}
