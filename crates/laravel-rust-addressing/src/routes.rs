//! JSON controllers from galahad/laravel-addressing 4.0.0 (MIT).

use indexmap::IndexMap;
use laravel::container::{Inject, Registrar};
use laravel::http::{IntoResponse, Json, Request, Response, StatusCode};
use serde::Serialize;

use crate::{AdapterError, Addressing};

/// Mounts both JSON routes from `Galahad\LaravelAddressing\Support\AddressingServiceProvider::bootRoutes`.
///
/// ```
/// use laravel::Application;
/// use laravel_rust_addressing::{AddressingConfig, AddressingServiceProvider, routes::register_routes};
///
/// let _builder = Application::configure()
///     .with_providers(|providers| { providers.add(AddressingServiceProvider); })
///     .with_config(|config, _env| { config.section_mut::<AddressingConfig>().routes_enabled = false; })
///     .with_services(|app| register_routes(app, "addresses"));
/// ```
pub fn register_routes(app: &mut Registrar, prefix: &str) {
    let prefix = prefix.trim_matches('/');
    let countries = if prefix.is_empty() {
        "/countries".to_owned()
    } else {
        format!("/{prefix}/countries")
    };
    let areas = format!("{countries}/{{country_code}}/administrative-areas");
    app.routing().routes(move |route| {
        route.get(&countries, countries_controller);
        route.get(&areas, administrative_areas_controller);
    });
}

#[laravel::query]
struct LocaleQuery {
    locale: Option<String>,
}

#[derive(Serialize)]
struct Options<'a> {
    label: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    country_code: Option<&'a str>,
    options: IndexMap<String, String>,
}

/// Serves `Galahad\LaravelAddressing\Support\Http\CountriesController`, for example `/galahad/addressing/countries?locale=nl`.
pub async fn countries_controller(
    addressing: Inject<Addressing>,
    request: Request,
) -> laravel::Result<Response> {
    let query: LocaleQuery = request.query().await?;
    let countries = addressing.try_countries(query.locale.as_deref())?;
    Ok(Json(Options {
        label: "Countries",
        country_code: None,
        options: countries.to_select_array(),
    })
    .into_response())
}

/// Serves `Galahad\LaravelAddressing\Support\Http\AdministrativeAreasController`, for example
/// `/galahad/addressing/countries/us/administrative-areas`. A custom route requires a `country_code` parameter.
pub async fn administrative_areas_controller(
    addressing: Inject<Addressing>,
    request: Request,
) -> laravel::Result<Response> {
    let query: LocaleQuery = request.query().await?;
    let country_code = request.route("country_code").ok_or_else(|| laravel::abort(404))?;
    let country = match addressing.try_country(country_code, query.locale.as_deref()) {
        Err(AdapterError::CountryNotFound { .. }) => {
            return Ok((
                StatusCode::NOT_FOUND,
                Json(NotFound {
                    message: format!("No country found for code '{country_code}'"),
                }),
            )
                .into_response());
        }
        result => result?,
    };
    let areas = country.try_administrative_areas()?;
    let label = area_label(
        country.administrative_area_label().unwrap_or("state"),
        areas.len(),
    );
    Ok(Json(Options {
        label: &label,
        country_code: Some(country_code),
        options: areas.to_select_array(),
    })
    .into_response())
}

#[derive(Serialize)]
struct NotFound {
    message: String,
}

fn area_label(area_type: &str, count: usize) -> String {
    let mut label = area_type
        .split('_')
        .map(|word| {
            let mut chars = word.chars();
            chars
                .next()
                .into_iter()
                .flat_map(char::to_uppercase)
                .chain(chars)
                .collect::<String>()
        })
        .collect::<Vec<_>>()
        .join(" ");
    if count != 1 {
        match label.as_str() {
            "County" => label = "Counties".into(),
            "Parish" => label.push_str("es"),
            _ => label.push('s'),
        }
    }
    label
}
