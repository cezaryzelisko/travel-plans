use askama::Template;
use axum::{
    extract::{Path, State},
    response::Html,
};

use crate::{
    api::app_error::AppError,
    domain::country_code::CountryCode,
    state::AppState,
    view::{
        dtos::updated_countries_event_dto::create_updated_countries_header,
        fragments::country_details::CountryDetailsTemplate,
    },
};

pub async fn mark_country_as_visited(
    State(state): State<AppState>,
    Path(raw_country_code): Path<String>,
) -> Result<([(&'static str, String); 1], Html<String>), AppError> {
    let country_code =
        CountryCode::parse(raw_country_code).map_err(|e| AppError::InvalidInput(e.into()))?;
    let country = state
        .countries_repository
        .mark_as_visited(&country_code)
        .await?;
    let template = CountryDetailsTemplate::new(&country).render()?;
    let headers = create_updated_countries_header(&country)?;

    Ok((headers, Html(template)))
}
