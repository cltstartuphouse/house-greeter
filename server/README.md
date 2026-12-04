# server

A small HTTP API for the greeter, built with [axum](https://github.com/tokio-rs/axum). It answers questions from the same FAQ the [agent](../agent/README.md) uses, so a phone, a web page or a voice step can ask the greeter something.

## Run it

From the repo root, with [mise](https://mise.jdx.dev):

```bash
mise run server:run
curl localhost:8080/health
curl localhost:8080/faq
curl -X POST localhost:8080/ask -H 'content-type: application/json' -d '{"question":"where can I park?"}'
```

## Endpoints

| Route | What it does |
| --- | --- |
| `GET /health` | `ok` when the server is up |
| `GET /faq` | The questions the FAQ knows, as a JSON list. Answers aren't included, because some are private. |
| `POST /ask` | `{"question": "..."}` gets `{"answer": "...", "matched": "Where do I park?"}`. `matched` is `null` when nothing in the FAQ matched. A blank question gets a 422. |

Errors come back as `{"error": "..."}`.

## Settings

| Variable | Default | What it is |
| --- | --- | --- |
| `GREETER_ADDR` | `127.0.0.1:8080` | Where to listen. Use `0.0.0.0:8080` to reach it from other machines. |
| `GREETER_DOCS` | the repo's `docs/` | The folder with the FAQ. `faq.local.md` is used when it exists, otherwise `faq.example.md`. |
| `RUST_LOG` | `info` | How much it logs |

## Where things live

Same layout as a larger axum service, so it can grow:

| File | What it does |
| --- | --- |
| `src/main.rs` | Reads the settings, loads the FAQ, serves until Ctrl-C |
| `src/routes.rs` | Puts every feature's routes together, plus `/health` |
| `src/features/` | One module per resource, with its routes and tests (`faq.rs` today) |
| `src/wire.rs` | The JSON request and response types |
| `src/error.rs` | The one error type handlers return |
| `src/state.rs` | What handlers share |
| `src/config.rs` | Settings from the environment |

The FAQ matching itself lives in `agent/src/faq.rs` and is shared, so the server and the greeter always give the same answer.
