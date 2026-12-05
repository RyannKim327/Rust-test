mod route;
use route::index::home;

use axum::{
    routing::get,
    Router,
};

#[tokio::main]
async fn main() {
dotenvy::dotenv().ok();

    let HOST = std::env::var("HOST")
        .unwrap_or("127.0.0.1".to_string());

    let PORT = std::env::var("PORT")
        .unwrap_or("3000".to_string());
    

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
