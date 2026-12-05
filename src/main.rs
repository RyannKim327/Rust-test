mod route;
use route::index::home;

use axum::{
    routing::get,
    Router,
};

#[tokio::main]
async fn main() {

    const HOST: &str = "127.0.0.1";
    const PORT: u16 = 3000;

    let app = Router::new()
        .route("/", get(home));

    let listener = tokio::net::TcpListener::bind(format!("{}:{}", HOST, PORT))
        .await
        .unwrap();
    
    println!("Running server in {}:{}", HOST, PORT);

    axum::serve(listener, app)
        .await
    .unwrap();
}
