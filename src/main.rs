mod api;
mod pages;

use axum::Router;
use leptos::prelude::*;

use leptos_axum::{LeptosRoutes, generate_route_list};
use pages::App;

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();

    let conf = get_configuration(None).unwrap();
    let leptos_options = conf.leptos_options;

    let host = std::env::var("HOST").unwrap_or("127.0.0.1".to_string());

    let port = std::env::var("PORT").unwrap_or("3000".to_string());

    let routes = generate_route_list(App);

    let app = Router::<LeptosOptions>::new()
        .merge(api::endpoint_control())
        .leptos_routes(&leptos_options, routes, App)
        .with_state(leptos_options);

    let listener = tokio::net::TcpListener::bind(format!("{}:{}", host, port))
        .await
        .unwrap();

    println!("Running server in {}:{}", host, port);

    axum::serve(listener, app).await.unwrap();
}
