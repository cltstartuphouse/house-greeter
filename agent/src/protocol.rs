//! The lines the firmware sends over serial, one event per line.
//! Keep this in step with firmware/src/main.rs and the table in agent/README.md.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Event {
  /// The board booted and is listening.
  Ready,
  /// Someone stepped up to the door.
  Arrival,
  /// The doorway is empty again.
  Clear,
  /// The push-to-talk button was pressed.
  PttDown,
  /// The push-to-talk button was released.
  PttUp,
}

impl Event {
  /// Parses one line from the board. Returns None for anything unknown.
  pub fn parse(line: &str) -> Option<Event> {
    match line
      .trim()
      .to_ascii_lowercase()
      .as_str()
    {
      "ready" => Some(Event::Ready),
      "arrival" => Some(Event::Arrival),
      "clear" => Some(Event::Clear),
      "ptt down" => Some(Event::PttDown),
      "ptt up" => Some(Event::PttUp),
      _ => None,
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn parses_board_lines() {
    assert_eq!(
      Event::parse("arrival\r"),
      Some(Event::Arrival)
    );
    assert_eq!(
      Event::parse("  PTT DOWN "),
      Some(Event::PttDown)
    );
    assert_eq!(
      Event::parse("ptt up"),
      Some(Event::PttUp)
    );
    assert_eq!(
      Event::parse("clear"),
      Some(Event::Clear)
    );
    assert_eq!(
      Event::parse("ready"),
      Some(Event::Ready)
    );
  }

  #[test]
  fn ignores_unknown_lines() {
    assert_eq!(Event::parse(""), None);
    assert_eq!(
      Event::parse("where is the coffee?"),
      None
    );
  }
}
