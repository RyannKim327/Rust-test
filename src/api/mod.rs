pub mod index;
use axum::{Router, routing::get};
use leptos::config::LeptosOptions;

pub fn endpoint_control() -> Router<LeptosOptions> {
    Router::<LeptosOptions>::new().route("/api", get(index::home))
}
