//! Runs the server: reads the settings, loads the FAQ and greetings, and serves the web page and
//! the API until stopped (Ctrl-C).

use std::process::ExitCode;
use std::sync::Arc;

use greeter_agent::faq::{self, Faq};
use greeter_agent::greetings::Greetings;
use greeter_server::config::Config;
use greeter_server::state::AppState;

#[tokio::main]
async fn main() -> ExitCode {
  tracing_subscriber::fmt()
    .with_env_filter(
      tracing_subscriber::EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info")),
    )
    .init();
  let config = Config::from_env();

  let faq_path = faq::default_path(&config.docs);
  let faq = match std::fs::read_to_string(&faq_path) {
    Ok(text) => Faq::parse(&text),
    Err(error) => {
      tracing::error!(
        "can't read the FAQ {}: {error}",
        faq_path.display()
      );
      return ExitCode::FAILURE;
    }
  };
  tracing::info!(
    "loaded {} FAQ answers from {}",
    faq.len(),
    faq_path.display()
  );

  let listener = match tokio::net::TcpListener::bind(config.addr).await {
    Ok(listener) => listener,
    Err(error) => {
      tracing::error!(
        "can't listen on {}: {error}",
        config.addr
      );
      return ExitCode::FAILURE;
    }
  };
  tracing::info!(
    "listening on http://{}",
    config.addr
  );

  let greetings = Greetings::load(&config.docs);
  let app = greeter_server::app(AppState {
    faq: Arc::new(faq),
    greetings: Arc::new(greetings),
  });
  let shutdown = async {
    let _ = tokio::signal::ctrl_c().await;
  };
  match axum::serve(listener, app)
    .with_graceful_shutdown(shutdown)
    .await
  {
    Ok(()) => ExitCode::SUCCESS,
    Err(error) => {
      tracing::error!("server stopped: {error}");
      ExitCode::FAILURE
    }
  }
}
