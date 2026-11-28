mod api;
mod domain;
mod providers;
mod repositories;
mod state;
mod view;

use std::sync::Arc;

use axum::{
    Router,
    routing::{get, patch, post},
};
use tower_http::services::ServeDir;

use crate::{
    api::handlers::{
        country_creation::create_country, country_details::get_country_details,
        country_visit::mark_country_as_visited, home::get_home_page,
    },
    providers::{
        in_memory_countries_repository::InMemoryCountriesRepository,
        in_memory_tags_repository::InMemoryTagsRepository,
    },
    state::AppState,
};

#[tokio::main]
async fn main() {
    let address = "0.0.0.0:3000";
    let state = AppState::new(
        Arc::new(InMemoryCountriesRepository::new()),
        Arc::new(InMemoryTagsRepository::new()),
    );

    let app = Router::new()
        .route("/", get(get_home_page))
        .route("/countries/{code}", get(get_country_details))
        .route("/countries/{code}/visit", patch(mark_country_as_visited))
        .route("/countries", post(create_country))
        .nest_service("/public", ServeDir::new("public"))
        .with_state(state);
    let listener = tokio::net::TcpListener::bind(address)
        .await
        .expect("Failed to bind to the address");
    println!("App is running on: http://{}", address);

    axum::serve(listener, app)
        .await
        .expect("Failed to serve the app");
}
