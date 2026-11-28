use askama::Template;
use axum::{extract::State, http::StatusCode, response::Html};
use axum_extra::extract::Form;

use crate::{
    api::app_error::AppError,
    domain::{country::Country, country_code::CountryCode, country_name::CountryName},
    state::AppState,
    view::{
        dtos::{
            country_create_dto::CountryCreateDto,
            updated_countries_event_dto::create_updated_countries_header,
        },
        fragments::country_details::CountryDetailsTemplate,
    },
};

pub async fn create_country(
    State(state): State<AppState>,
    Form(form): Form<CountryCreateDto>,
) -> Result<(StatusCode, [(&'static str, String); 1], Html<String>), AppError> {
    let country_name =
        CountryName::parse(form.name).map_err(|e| AppError::InvalidInput(e.into()))?;
    let country_code =
        CountryCode::parse(form.code).map_err(|e| AppError::InvalidInput(e.into()))?;
    let tags = state
        .tags_repository
        .find_many_by_labels(&form.tags)
        .await?;
    let country = Country::new(country_name, country_code).with_tags(tags);
    let country = state.countries_repository.create(country).await?;
    let template = CountryDetailsTemplate::new(&country).render()?;
    let headers = create_updated_countries_header(&country)?;

    Ok((StatusCode::CREATED, headers, Html(template)))
}
