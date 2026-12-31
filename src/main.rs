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
        config::Config, db_countries_repository::repository::DbCountriesRepository,
        db_tags_repository::repository::DbTagsRepository, postgres_client::create_postgres_pool,
    },
    state::AppState,
};

#[tokio::main]
async fn main() {
    let config = Config::from_env().expect("failed to load config from env vars");
    let postgres_pool = create_postgres_pool(&config)
        .await
        .expect("failed to build postgres client");
    let state = AppState::new(
        Arc::new(DbCountriesRepository::new(postgres_pool.clone())),
        Arc::new(DbTagsRepository::new(postgres_pool)),
    );

    let app = Router::new()
        .route("/", get(get_home_page))
        .route("/countries/{code}", get(get_country_details))
        .route("/countries/{code}/visit", patch(mark_country_as_visited))
        .route("/countries", post(create_country))
        .nest_service("/public", ServeDir::new("public"))
        .with_state(state);
    let listener = tokio::net::TcpListener::bind(&config.api_address)
        .await
        .expect("failed to bind to the address");
    println!("App is running on: http://{}", config.api_address);

    axum::serve(listener, app)
        .await
        .expect("failed to serve the app");
}
