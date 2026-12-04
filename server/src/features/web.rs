//! The greeter's web page (`/`): a "Someone's here" button and a question box.
//!
//! Rendered on the server with Leptos and sent as plain HTML. The buttons are ordinary forms that
//! post back here, and each answer comes back as a fresh page. No WebAssembly, no JavaScript.

use axum::Router;
use axum::extract::{Form, State};
use axum::response::Html;
use axum::routing::{get, post};
use leptos::prelude::*;
use serde::Deserialize;

use crate::features::faq;
use crate::state::AppState;

/// The routes.
pub fn routes() -> Router<AppState> {
  Router::new()
    .route("/", get(home))
    .route("/arrive", post(arrive))
    .route("/question", post(question))
}

/// What the greeter last said, shown at the top of the page.
struct Said {
  /// What the visitor asked, if they asked something.
  asked: Option<String>,
  /// What the greeter answered.
  text: String,
}

async fn home() -> Html<String> {
  Html(page(None))
}

/// The "Someone's here" button: the same as the door sensor noticing someone.
async fn arrive(State(state): State<AppState>) -> Html<String> {
  Html(page(Some(Said {
    asked: None,
    text: state
      .greetings
      .next()
      .to_string(),
  })))
}

#[derive(Deserialize)]
struct QuestionForm {
  question: String,
}

async fn question(State(state): State<AppState>, Form(form): Form<QuestionForm>) -> Html<String> {
  let asked = form
    .question
    .trim()
    .to_string();
  if asked.is_empty() {
    return Html(page(None));
  }
  let text = faq::answer(&state.faq, &asked).answer;
  Html(page(Some(Said {
    asked: Some(asked),
    text,
  })))
}

/// The whole page. Leptos escapes every value it puts in, so nothing typed into the form can
/// turn into markup.
fn page(said: Option<Said>) -> String {
  let said = said.map(|said| {
    view! {
      <section class="said">
        {said.asked.map(|asked| view! { <p class="asked">"You asked: " {asked}</p> })}
        <p class="answer">{said.text}</p>
      </section>
    }
  });
  let body = view! {
    <main>
      <h1>"CLT Startup House"</h1>
      {said}
      <form method="post" action="/arrive">
        <button class="arrive" type="submit">"Someone's here"</button>
      </form>
      <form method="post" action="/question" class="ask">
        <input name="question" placeholder="Ask about wifi, parking, coffee..." autocomplete="off" required />
        <button type="submit">"Ask"</button>
      </form>
    </main>
  };
  format!(
    "<!DOCTYPE html><html lang=\"en\"><head><meta charset=\"utf-8\">\
     <meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\
     <title>House greeter</title><style>{STYLE}</style></head><body>{}</body></html>",
    body.to_html()
  )
}

const STYLE: &str = "
body { margin: 0; font-family: system-ui, sans-serif; background: #f6f4ef; color: #1d1d1b; }
main { max-width: 32rem; margin: 0 auto; padding: 3rem 1.5rem; }
h1 { font-size: 1.5rem; margin: 0 0 2rem; }
.said { background: #fff; border-radius: 12px; padding: 1rem 1.25rem; margin-bottom: 2rem; }
.said p { margin: 0.25rem 0; white-space: pre-line; }
.asked { color: #6b6b66; font-size: 0.9rem; }
.answer { font-size: 1.25rem; }
form { margin: 0 0 1rem; }
button, input { font: inherit; border-radius: 10px; border: 1px solid #c9c6bd; padding: 0.75rem 1rem; }
button { background: #1d1d1b; color: #fff; border-color: #1d1d1b; cursor: pointer; }
.arrive { width: 100%; font-size: 1.25rem; padding: 1.25rem; }
.ask { display: flex; gap: 0.5rem; }
.ask input { flex: 1; min-width: 0; }
";

#[cfg(test)]
mod tests {
  use axum::body::Body;
  use axum::http::{Request, StatusCode, header};
  use tower::ServiceExt as _;

  const FAQ: &str = "## Where do I park?\n\nBehind the house.\n";

  async fn send(request: Request<Body>) -> (StatusCode, String) {
    let response = crate::routes::test_app(FAQ)
      .oneshot(request)
      .await
      .unwrap();
    let status = response.status();
    let body = axum::body::to_bytes(
      response.into_body(),
      usize::MAX,
    )
    .await
    .unwrap();
    (
      status,
      String::from_utf8(body.to_vec()).unwrap(),
    )
  }

  fn form(path: &str, body: &str) -> Request<Body> {
    Request::post(path)
      .header(
        header::CONTENT_TYPE,
        "application/x-www-form-urlencoded",
      )
      .body(Body::from(body.to_string()))
      .unwrap()
  }

  #[tokio::test]
  async fn home_has_both_forms() {
    let (status, html) = send(
      Request::get("/")
        .body(Body::empty())
        .unwrap(),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert!(html.starts_with("<!DOCTYPE html>"));
    assert!(html.contains("action=\"/arrive\""));
    assert!(html.contains("action=\"/question\""));
  }

  #[tokio::test]
  async fn arriving_shows_a_greeting() {
    let (_, html) = send(form("/arrive", "")).await;
    assert!(html.contains("Hello!"));
  }

  #[tokio::test]
  async fn asking_shows_the_answer() {
    let (_, html) = send(form(
      "/question",
      "question=where+can+I+park",
    ))
    .await;
    assert!(html.contains("Behind the house."));
    assert!(html.contains("where can I park"));
  }

  #[tokio::test]
  async fn escapes_what_people_type() {
    let (_, html) = send(form(
      "/question",
      "question=%3Cscript%3Ealert(1)%3C%2Fscript%3E",
    ))
    .await;
    assert!(!html.contains("<script>"));
    assert!(html.contains("&lt;script&gt;"));
  }
}
