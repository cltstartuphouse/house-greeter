//! The greeter's HTTP API: ask the FAQ a question over JSON.
//!
//! Laid out by concern: `features/` holds each resource's routes, `routes.rs` assembles them,
//! `state.rs` is what handlers share, `error.rs` the error they all return, `wire.rs` the JSON
//! that crosses the wire, and `config.rs` the settings read from the environment.

pub mod config;
mod error;
pub mod features;
mod routes;
pub mod state;
pub mod wire;

pub use routes::app;
