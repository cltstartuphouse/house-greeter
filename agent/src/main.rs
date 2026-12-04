//! House greeter agent: runs on the UNO Q's Linux side, or on a laptop to develop.
//!
//! It reads events from the board (or from your keyboard with --simulate),
//! greets whoever arrives and answers typed questions from the FAQ.

use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::sync::mpsc;
use std::time::Duration;
use std::{env, fs, process, thread};

use greeter_agent::DEFAULT_DOCS_DIR;
use greeter_agent::faq::{self, Faq};
use greeter_agent::protocol::Event;

/// Must match BAUD in firmware/src/main.rs.
const BAUD: u32 = 115_200;

const USAGE: &str = "\
house greeter agent

usage:
  greeter-agent --simulate       no board needed: type events or questions
  greeter-agent --port <path>    read events from the microcontroller
                                 (on the UNO Q itself: --port /dev/ttyHS1)
  greeter-agent --list-ports     show serial ports

options:
  --docs <dir>    folder with the FAQ and greetings (default: the repo's docs/)
  --faq <path>    FAQ file (default: <docs>/faq.local.md, else <docs>/faq.example.md)
";

/// Everything the agent reacts to, wherever it came from.
enum Input {
  Event(Event),
  Question(String),
}

fn main() {
  let args: Vec<String> = env::args().skip(1).collect();
  let flag_value = |name: &str| {
    args
      .iter()
      .position(|a| a == name)
      .and_then(|i| args.get(i + 1))
      .cloned()
  };

  if args
    .iter()
    .any(|a| a == "--list-ports")
  {
    list_ports();
    return;
  }

  let docs = flag_value("--docs").map_or_else(
    || PathBuf::from(DEFAULT_DOCS_DIR),
    PathBuf::from,
  );
  let faq = load_faq(
    &docs,
    flag_value("--faq").map(PathBuf::from),
  );
  let greetings = load_greetings(&docs);
  let (tx, rx) = mpsc::channel::<Input>();

  if args
    .iter()
    .any(|a| a == "--simulate")
  {
    println!("Simulating. Type: arrival, clear, ptt down, ptt up, or a question. Ctrl-D quits.");
    spawn_keyboard(tx, true);
  } else if let Some(port) = flag_value("--port") {
    spawn_serial(&port, tx.clone());
    println!("Listening on {port}. Type a question any time.");
    spawn_keyboard(tx, false);
  } else {
    eprint!("{USAGE}");
    process::exit(2);
  }

  let mut next_greeting = 0;
  for input in rx {
    match input {
      Input::Event(Event::Ready) => println!("[board] ready"),
      Input::Event(Event::Arrival) => {
        // Everyone gets the same treatment: no names, nothing recorded.
        let line = &greetings[next_greeting % greetings.len()];
        next_greeting += 1;
        say(line);
      }
      Input::Event(Event::Clear) => println!("[board] doorway clear"),
      // Push-to-talk: the mic would only be on between down and up (issue #6).
      // For now, the question is typed instead.
      Input::Event(Event::PttDown) => println!("[board] listening... (type your question)"),
      Input::Event(Event::PttUp) => println!("[board] stopped listening"),
      Input::Question(q) => match faq.answer(&q) {
        Some(entry) => say(&entry.answer),
        None => say(faq::NO_ANSWER),
      },
    }
  }
}

/// The one place the greeter talks. Today it prints; a speaker or screen hooks in here.
fn say(text: &str) {
  println!("greeter: {text}");
}

fn load_faq(docs: &Path, path: Option<PathBuf>) -> Faq {
  let path = path.unwrap_or_else(|| faq::default_path(docs));
  match fs::read_to_string(&path) {
    Ok(text) => {
      let faq = Faq::parse(&text);
      println!(
        "Loaded {} FAQ answers from {}",
        faq.len(),
        path.display()
      );
      faq
    }
    Err(err) => {
      eprintln!(
        "Couldn't read FAQ {}: {err}",
        path.display()
      );
      process::exit(1);
    }
  }
}

/// One greeting per line in docs/greetings.txt; lines starting with # are comments.
fn load_greetings(docs: &Path) -> Vec<String> {
  let lines: Vec<String> = fs::read_to_string(docs.join("greetings.txt"))
    .unwrap_or_default()
    .lines()
    .map(str::trim)
    .filter(|l| !l.is_empty() && !l.starts_with('#'))
    .map(String::from)
    .collect();
  if lines.is_empty() { vec!["Welcome to CLT Startup House!".to_string()] } else { lines }
}

/// Reads typed lines. In simulate mode, lines that look like events become events.
fn spawn_keyboard(tx: mpsc::Sender<Input>, events_too: bool) {
  thread::spawn(move || {
    for line in std::io::stdin()
      .lock()
      .lines()
      .map_while(Result::ok)
    {
      let line = line.trim().to_string();
      if line.is_empty() {
        continue;
      }
      let input = match Event::parse(&line) {
        Some(event) if events_too => Input::Event(event),
        _ => Input::Question(line),
      };
      if tx.send(input).is_err() {
        break;
      }
    }
    // End of input drops tx. In --simulate that ends the main loop once it has
    // handled everything queued; with --port the board keeps it running.
  });
}

fn spawn_serial(path: &str, tx: mpsc::Sender<Input>) {
  let port = serialport::new(path, BAUD)
    .timeout(Duration::from_secs(60 * 60))
    .open()
    .unwrap_or_else(|err| {
      eprintln!("Couldn't open {path}: {err}\nTry --list-ports to find the Arduino.");
      process::exit(1);
    });
  thread::spawn(move || {
    let mut reader = BufReader::new(port);
    let mut line = String::new();
    loop {
      line.clear();
      match reader.read_line(&mut line) {
        Ok(0) => break,
        Ok(_) => match Event::parse(&line) {
          Some(event) => {
            if tx
              .send(Input::Event(event))
              .is_err()
            {
              break;
            }
          }
          None => eprintln!(
            "[board] unknown line: {}",
            line.trim()
          ),
        },
        Err(err) if err.kind() == std::io::ErrorKind::TimedOut => continue,
        Err(err) => {
          eprintln!("Lost the board: {err}");
          process::exit(1);
        }
      }
    }
  });
}

fn list_ports() {
  match serialport::available_ports() {
    Ok(ports) if ports.is_empty() => println!("No serial ports found. Is the Arduino plugged in?"),
    Ok(ports) => ports
      .iter()
      .for_each(|p| println!("{}", p.port_name)),
    Err(err) => eprintln!("Couldn't list ports: {err}"),
  }
}
