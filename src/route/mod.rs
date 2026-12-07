pub mod index;

use axum::{
    Router,
    routing::get
};

pub fn endpoint_control(app: Router) -> Router {
    app.route("/", get(index::home))
}
