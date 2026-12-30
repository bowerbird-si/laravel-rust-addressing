//! Adapter conformance against the checked-in Laravel PHP 8.5 oracle and Laravel for Rust integration.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use indexmap::IndexMap;
use laravel::Application;
use laravel::config::app::Environment;
use laravel::testing::MakesHttpRequests;
use laravel::validation::Valid;
use laravel_rust_addressing::translations::validation_message;
use laravel_rust_addressing::{
    AdapterError, Addressing, AddressingConfig, AddressingServiceProvider, AdministrativeAreaCodeRule,
    AdministrativeAreaNameRule, AdministrativeAreaRule, CountryCodeRule, CountryNameRule, CountryRule,
    PostalCodeRule, routes::register_routes,
};
use serde::Deserialize;
use serde_json::{Value, json};

const PREFIX: &str = "/galahad/addressing";

struct Case(Value);

impl Case {
    fn id(&self) -> &str {
        self.0["id"].as_str().expect("fixture ID")
    }

    fn string(&self, key: &str) -> &str {
        self.0[key]
            .as_str()
            .unwrap_or_else(|| panic!("{}: missing {key}", self.id()))
    }

    fn check(&self, actual: Value) {
        assert_eq!(actual, self.0["expected"], "{}", self.id());
    }

    fn sample(&self, actual: &Value, key: &str) {
        let expected = self.0[key]
            .as_object()
            .unwrap_or_else(|| panic!("{}: missing {key}", self.id()));
        for (code, name) in expected {
            assert_eq!(actual[code], *name, "{}: option {code}", self.id());
        }
    }

    fn validation(&self) -> (&str, &str, Vec<&str>) {
        let rules = self.0["rules"].as_object().expect("fixture rules");
        assert_eq!(rules.len(), 1, "{}", self.id());
        let (field, rule) = rules.iter().next().expect("fixture rule");
        let rule = rule
            .as_str()
            .unwrap_or_else(|| panic!("{}: missing rule", self.id()));
        let (name, parameters) = rule
            .split_once(':')
            .map_or((rule, Vec::new()), |(name, parameters)| {
                (name, parameters.split(',').collect())
            });
        let value = self.0["data"][field]
            .as_str()
            .unwrap_or_else(|| panic!("{}: missing {field}", self.id()));
        (name, value, parameters)
    }

    fn input(&self, key: &str) -> Option<&str> {
        self.0["data"][key].as_str()
    }
}

fn fixtures() -> impl Iterator<Item = Case> {
    #[derive(Deserialize)]
    struct Fixtures {
        cases: Vec<Value>,
    }
    let fixtures: Fixtures = serde_json::from_str(include_str!("../../../conformance/fixtures/laravel.json"))
        .expect("valid Laravel fixtures");
    assert_eq!(fixtures.cases.len(), 60);
    fixtures.cases.into_iter().map(Case)
}

fn cases(ops: &[&str], count: usize) -> Vec<Case> {
    let cases: Vec<_> = fixtures()
        .filter(|case| ops.contains(&case.string("op")))
        .collect();
    assert_eq!(cases.len(), count, "{ops:?}");
    cases
}

fn validation_cases(names: &[&str], count: usize) -> Vec<Case> {
    let cases: Vec<_> = fixtures()
        .filter(|case| case.string("op") == "validate" && names.contains(&case.validation().0))
        .collect();
    assert_eq!(cases.len(), count, "{names:?}");
    cases
}

#[test]
fn config_defaults_match_php_fixture() {
    for case in cases(&["config_defaults"], 1) {
        let config = AddressingConfig::default();
        case.check(json!({"routes": {"enabled": config.routes_enabled, "prefix": config.routes_prefix}}));
        assert_eq!(config.locale, "en", "{}", case.id());
        assert_eq!(config.fallback_locale, "en", "{}", case.id());
    }
}

#[test]
fn translations_match_php_fixtures() {
    let keys = [
        "country",
        "country_code",
        "country_name",
        "administrative_area",
        "administrative_area_code",
        "administrative_area_name",
        "postal_code",
    ];
    for case in cases(&["translations"], 2) {
        let locale = case.string("locale");
        let rendered = keys
            .into_iter()
            .map(|key| {
                (
                    key.to_owned(),
                    json!(validation_message(locale, key, ":attribute", ":type")),
                )
            })
            .collect();
        case.check(Value::Object(rendered));
    }
    assert_eq!(
        validation_message("pt_BR", "country_code", "origem", ""),
        "O campo origem não possui um código de país válido."
    );
    assert_eq!(
        validation_message("nl", "postal_code", "delivery code", "zip"),
        "The delivery code field does not seem to be a valid zip."
    );
}

#[test]
fn addressing_country_lookups_match_php_fixtures() {
    let addressing = Addressing::new();
    for case in cases(
        &["country", "country_or_fail", "country_by_name", "find_country"],
        12,
    ) {
        let actual = match case.string("op") {
            "country" => json!(addressing.country(case.string("code")).map(|country| json!({
                "country_code": country.country_code(),
                "name": country.name(),
                "administrative_area_label": country.administrative_area_label(),
                "locality_label": country.locality_label(),
                "administrative_area_count": country.administrative_areas().len(),
            }))),
            "country_or_fail" => {
                let code = case.string("code");
                let error = addressing.country_or_fail(code).expect_err(case.id());
                let AdapterError::CountryNotFound { code: missing } = &error else {
                    panic!("{}: expected CountryNotFound, got {error}", case.id());
                };
                assert_eq!(missing, code, "{}", case.id());
                json!({
                    "ok": false,
                    "exception": "Galahad\\LaravelAddressing\\Exceptions\\CountryNotFoundException",
                    "message": error.to_string(),
                })
            }
            "country_by_name" => json!(
                addressing
                    .country_by_name(case.string("name"))
                    .map(|country| country.country_code().to_owned())
            ),
            "find_country" => json!(
                addressing
                    .find_country(case.string("input"))
                    .map(|country| country.country_code().to_owned())
            ),
            op => panic!("{}: unhandled operation {op}", case.id()),
        };
        case.check(actual);
    }
}

#[test]
fn country_and_subdivision_entities_match_php_fixtures() {
    let addressing = Addressing::new();
    let us = addressing.country_or_fail("US").expect("US");
    let be = addressing.country_or_fail("BE").expect("BE");
    let ops = [
        "country_is",
        "administrative_area",
        "administrative_area_or_fail",
        "administrative_area_by_name",
        "find_administrative_area",
        "to_select_array",
    ];
    for case in cases(&ops, 13) {
        if case.string("op") == "country_is" {
            let other_us = addressing.country_in_locale("us", Some("fr"));
            case.check(json!({"us_is_us": us.is(other_us.as_ref()), "us_is_be": us.is(Some(&be)), "us_is_null": us.is(None)}));
            continue;
        }
        let country = addressing
            .country_or_fail(case.string("country_code"))
            .unwrap_or_else(|error| panic!("{}: {error}", case.id()));
        let actual = match case.string("op") {
            "administrative_area" => {
                json!(country.administrative_area(case.string("code")).map(|area| {
                    json!({"code": area.code(), "name": area.name(), "locale": area.locale()})
                }))
            }
            "administrative_area_or_fail" => {
                let code = case.string("code");
                let error = country.administrative_area_or_fail(code).expect_err(case.id());
                let AdapterError::AdministrativeAreaNotFound {
                    code: missing,
                    country_code,
                } = &error
                else {
                    panic!("{}: expected AdministrativeAreaNotFound, got {error}", case.id());
                };
                assert_eq!(missing, code, "{}", case.id());
                assert_eq!(country_code, country.country_code(), "{}", case.id());
                json!({
                    "ok": false,
                    "exception": "Galahad\\LaravelAddressing\\Exceptions\\AdministrativeAreaNotFoundException",
                    "message": error.to_string(),
                })
            }
            "administrative_area_by_name" => json!(
                country
                    .administrative_area_by_name(case.string("name"))
                    .map(|area| area.code().to_owned())
            ),
            "find_administrative_area" => json!(
                country
                    .find_administrative_area(case.string("input"))
                    .map(|area| area.code().to_owned())
            ),
            "to_select_array" => {
                case.sample(&json!(country.administrative_areas().to_select_array()), "sample");
                continue;
            }
            op => panic!("{}: unhandled operation {op}", case.id()),
        };
        case.check(actual);
    }
}

#[test]
fn subdivision_hierarchy_and_fallbacks() {
    let addressing = Addressing::new();
    let br = addressing.country_or_fail("BR").expect("BR");
    let minas = br.administrative_area_or_fail("MG").expect("MG");
    let children = minas.children();
    let city = &children[0];
    assert!(children.country().is(Some(&br)));
    assert!(minas.is(children.parent()));
    assert!(minas.is(city.parent().as_ref()));
    assert!(city.country().is(Some(&br)));
    assert!(city.is(Some(&city.clone())));
    assert!(!city.is(children.get(1)));
    assert!(!city.is(Some(&minas)));
    assert!(!city.is(None));

    let us = addressing.country_in_locale("US", Some("fr")).expect("US");
    let california = us.administrative_area_or_fail("CA").expect("CA");
    assert_eq!(california.locale(), "fr");
    assert_eq!(
        california.postal_code_pattern(),
        us.address_format().postal_code_pattern()
    );
    assert_eq!(california.country_code(), "US");
    assert_eq!(california.id(), "CA");
    assert!(california.parent().is_none());
    assert_eq!(us.three_letter_code(), Some("USA"));
    assert_eq!(us.numeric_code(), Some("840"));
    assert_eq!(us.currency_code(), Some("USD"));
    assert!(us.timezones().iter().any(|zone| zone == "America/New_York"));
}

#[test]
fn country_validation_rules_match_php_fixtures() {
    let addressing = Addressing::new();
    for case in validation_cases(&["country", "country_code", "country_name"], 9) {
        let (rule, value, _) = case.validation();
        let passes = match rule {
            "country" => CountryRule::new().passes(&addressing, value),
            "country_code" => CountryCodeRule::new().passes(&addressing, value),
            "country_name" => CountryNameRule::new().passes(&addressing, value),
            _ => panic!("{}: unhandled rule {rule}", case.id()),
        };
        case.check(json!(passes));
    }
}

#[test]
fn administrative_area_validation_rules_match_php_fixtures() {
    let addressing = Addressing::new();
    for case in validation_cases(
        &[
            "administrative_area",
            "administrative_area_code",
            "administrative_area_name",
        ],
        10,
    ) {
        let (rule, value, parameters) = case.validation();
        let country = case.input(parameters.first().copied().unwrap_or("country"));
        let passes = match rule {
            "administrative_area" => AdministrativeAreaRule::new().passes(&addressing, value, country),
            "administrative_area_code" => {
                AdministrativeAreaCodeRule::new().passes(&addressing, value, country)
            }
            "administrative_area_name" => {
                AdministrativeAreaNameRule::new().passes(&addressing, value, country)
            }
            _ => panic!("{}: unhandled rule {rule}", case.id()),
        };
        case.check(json!(passes));
    }
    assert!(
        AdministrativeAreaRule::new()
            .country("US")
            .passes(&addressing, "pA", None)
    );
    assert!(!AdministrativeAreaRule::new().passes(&addressing, "PA", Some("XX")));
}

#[test]
fn postal_code_validation_rule_matches_php_fixtures() {
    let addressing = Addressing::new();
    let rule = PostalCodeRule::new();
    for case in validation_cases(&["postal_code"], 8) {
        let (_, value, parameters) = case.validation();
        let country = case.input(parameters.first().copied().unwrap_or("country"));
        let default_fields = ["administrative_area", "state", "province"];
        let fields = parameters
            .get(1)
            .map_or(default_fields.as_slice(), std::slice::from_ref);
        let area = fields.iter().find_map(|field| {
            case.input(field)
                .filter(|value| !value.is_empty() && *value != "0")
        });
        case.check(json!(rule.passes(&addressing, value, country, area)));
    }
    assert!(rule.passes(&addressing, "sw1a 1aa", Some("GB"), None));
    assert!(!rule.passes(&addressing, "prefix 1000", Some("BE"), None));
    assert!(rule.passes(&addressing, "anything", Some("HK"), None));
    assert!(!rule.passes(&addressing, "", Some("BE"), None));
}

fn app_builder() -> laravel::foundation::ApplicationBuilder {
    Application::configure()
        .with_env("APP_ENV", Environment::Testing.to_string())
        .with_env("APP_LOCALE", "en")
        .with_env("APP_FALLBACK_LOCALE", "en")
        .with_env("ADDRESSING_ROUTES_ENABLED", "true")
        .with_env("ADDRESSING_ROUTES_PREFIX", "galahad/addressing")
        .with_providers(|providers| {
            providers.add(AddressingServiceProvider);
        })
}

#[tokio::test]
async fn json_routes_match_php_fixtures() {
    let app = app_builder().create();
    for case in cases(
        &[
            "route_countries",
            "route_admin_areas",
            "route_admin_areas_not_found",
        ],
        5,
    ) {
        let op = case.string("op");
        let path = if op == "route_countries" {
            format!("{PREFIX}/countries")
        } else {
            format!(
                "{PREFIX}/countries/{}/administrative-areas",
                case.string("country_code")
            )
        };
        let response = app.get(&path).await;
        let expected_status = case.0["status"].as_u64().unwrap_or(404);
        assert_eq!(
            u64::from(response.status().as_u16()),
            expected_status,
            "{}: {}",
            case.id(),
            response.text()
        );
        let body: Value =
            serde_json::from_str(&response.text()).unwrap_or_else(|error| panic!("{}: {error}", case.id()));
        if op == "route_admin_areas_not_found" {
            case.check(json!({
                "ok": response.status().is_success(),
                "exception": "Symfony\\Component\\HttpKernel\\Exception\\NotFoundHttpException",
                "message": body["message"],
            }));
            continue;
        }
        assert_eq!(body["label"], case.0["label"], "{}", case.id());
        assert_eq!(
            body.get("country_code"),
            case.0.get("response_country_code"),
            "{}",
            case.id()
        );
        if let Some(count) = case.0.get("options_count") {
            // PHP's json_encode([]) encodes an empty PHP array as "[]", recorded in options_json.
            // Rust returns a consistent JSON object ("{}") for all countries (documented divergence).
            assert_eq!(
                case.0.get("options_json").and_then(Value::as_str),
                Some("[]"),
                "{}: expected PHP fixture to record empty array JSON shape",
                case.id()
            );
            let options = body["options"]
                .as_object()
                .unwrap_or_else(|| panic!("{}: expected options object", case.id()));
            assert_eq!(json!(options.len()), *count, "{}", case.id());
        } else {
            case.sample(&body["options"], "options_sample");
        }
    }
}

#[tokio::test]
async fn provider_resolves_facade_and_preserves_locale_order_in_json() -> laravel::Result<()> {
    #[derive(Deserialize)]
    struct CountryOptions {
        options: IndexMap<String, String>,
    }

    let app = app_builder()
        .with_env("APP_LOCALE", "nl")
        .with_env("APP_FALLBACK_LOCALE", "fr")
        .with_env("ADDRESSING_ROUTES_PREFIX", "/custom/")
        .create();
    let service = app.resolve::<Addressing>().await;
    assert_eq!(service.country_or_fail("be")?.name(), "België");

    app.scope(async || -> laravel::Result<()> {
        assert_eq!(
            laravel_rust_addressing::country("be")
                .await?
                .as_ref()
                .map(|item| item.name()),
            Some("België")
        );
        assert_eq!(
            laravel_rust_addressing::country_by_name("België")
                .await?
                .as_ref()
                .map(|item| item.country_code()),
            Some("BE")
        );
        assert_eq!(
            laravel_rust_addressing::find_country("be")
                .await?
                .as_ref()
                .map(|item| item.name()),
            Some("België")
        );
        assert_eq!(
            laravel_rust_addressing::country_or_fail("be").await?.name(),
            "België"
        );
        assert_eq!(
            laravel_rust_addressing::countries(Some("fr"))
                .await?
                .to_select_array()["BE"],
            "Belgique"
        );
        Ok(())
    })
    .await?;

    app.get(format!("{PREFIX}/countries")).await.assert_status(404);
    for (query, locale, belgium) in [
        ("", "nl", "België"),
        ("?locale=fr", "fr", "Belgique"),
        ("?locale=unknown", "fr", "Belgique"),
    ] {
        let response = app.get(format!("/custom/countries{query}")).await;
        response.assert_ok();
        let body: CountryOptions = serde_json::from_str(&response.text())?;
        let expected = service.country_repository().get_list(Some(locale))?;
        assert_eq!(body.options["BE"], belgium);
        assert_eq!(
            body.options.into_iter().collect::<Vec<_>>(),
            expected,
            "serialized order for {query:?}"
        );
    }
    Ok(())
}

#[tokio::test]
async fn disabled_routes_can_be_mounted_manually() {
    let app = app_builder()
        .with_env("ADDRESSING_ROUTES_ENABLED", "false")
        .create();
    app.get(format!("{PREFIX}/countries")).await.assert_status(404);
    app.get(format!("{PREFIX}/countries/us/administrative-areas"))
        .await
        .assert_status(404);

    let app = app_builder()
        .with_config(|config, _| {
            config.section_mut::<AddressingConfig>().routes_enabled = false;
        })
        .with_services(|app| register_routes(app, ""))
        .create();
    app.get("/countries").await.assert_ok();
    app.get("/countries/us/administrative-areas").await.assert_ok();
    app.get(format!("{PREFIX}/countries")).await.assert_status(404);
}

#[laravel::input]
#[validate(anyone)]
struct AddressInput {
    #[validate(required, CountryRule::new())]
    country: String,
    #[validate(required, AdministrativeAreaRule::new())]
    state: String,
    #[validate(required, PostalCodeRule::new())]
    postal_code: String,
}

async fn validate_address(Valid(input): Valid<AddressInput>) -> String {
    format!("{}, {}, {}", input.postal_code, input.state, input.country)
}

#[laravel::input]
#[validate(anyone)]
struct CustomFieldsInput {
    #[validate(required, CountryCodeRule::new())]
    nation: String,
    #[validate(required, AdministrativeAreaCodeRule::new().country_field("nation"))]
    region: String,
    #[validate(required, PostalCodeRule::new().country_field("nation").administrative_area_field("region"))]
    code: String,
}

async fn validate_custom(Valid(input): Valid<CustomFieldsInput>) -> String {
    format!("{}, {}, {}", input.code, input.region, input.nation)
}

#[laravel::input]
#[validate(anyone)]
struct NamesInput {
    #[validate(required, CountryNameRule::new())]
    country: String,
    #[validate(required, AdministrativeAreaNameRule::new().country("US"))]
    area: String,
}

async fn validate_names(Valid(input): Valid<NamesInput>) -> String {
    format!("{}, {}", input.area, input.country)
}

#[tokio::test]
async fn typed_laravel_input_applies_all_seven_rules() {
    let app = app_builder()
        .with_services(|app| {
            app.routing().routes(|route| {
                route.post("/address", validate_address);
                route.post("/custom", validate_custom);
                route.post("/names", validate_names);
            });
        })
        .create();
    let response = app
        .post("/address")
        .json(json!({"country": "Colombia", "state": "DC", "postal_code": "110111"}))
        .await;
    response.assert_ok().assert_see("110111, DC, Colombia");

    let response = app
        .post("/address")
        .json(json!({"country": "CO", "state": "DC", "postal_code": "910111"}))
        .await;
    response.assert_status(422);
    assert_eq!(
        response.json()["errors"]["postal_code"][0],
        "The postal code field does not seem to be a valid postal code."
    );

    app.post("/address")
        .json(json!({"country": "CO", "administrative_area": "AMA", "state": "DC", "postal_code": "910111"}))
        .await
        .assert_ok();

    app.post("/address")
        .json(json!({"country": "US", "state": "CA", "postal_code": ["90210"]}))
        .await
        .assert_status(422);

    app.post("/custom")
        .json(json!({"nation": "CO", "region": "AMA", "code": "910111"}))
        .await
        .assert_ok();
    app.post("/custom")
        .json(json!({"nation": "CO", "region": "AMA", "code": "110111"}))
        .await
        .assert_status(422);
    let response = app
        .post("/custom")
        .json(json!({"nation": "US", "region": "California", "code": "bad"}))
        .await;
    response.assert_status(422);
    assert_eq!(
        response.json()["errors"]["region"][0],
        "The region field is not a valid state code."
    );
    assert_eq!(
        response.json()["errors"]["code"][0],
        "The code field does not seem to be a valid zip."
    );

    app.post("/names")
        .json(json!({"country": "United States", "area": "California"}))
        .await
        .assert_ok();
    app.post("/names")
        .json(json!({"country": "US", "area": "CA"}))
        .await
        .assert_status(422);
}

#[tokio::test]
async fn typed_laravel_input_uses_portuguese_validation_messages() {
    let app = app_builder()
        .with_env("APP_LOCALE", "pt-br")
        .with_services(|app| {
            app.routing().routes(|route| {
                route.post("/address", validate_address);
            });
        })
        .create();
    let response = app
        .post("/address")
        .json(json!({"country": "XX", "state": "Invalid", "postal_code": "123"}))
        .await;
    response.assert_status(422);
    let body = response.json();
    assert_eq!(
        body["errors"]["country"][0],
        "O campo country não possui um nome de país válido."
    );
    assert_eq!(
        body["errors"]["state"][0],
        "O campo state não possui uma área administrativa válida."
    );
}

#[tokio::test]
async fn request_language_and_package_overrides() -> laravel::Result<()> {
    for pinned in [false, true] {
        let mut builder = app_builder().with_config(|config, _| {
            config.app.locale = "nl".into();
            config.app.fallback_locale = "fr".into();
        });
        if pinned {
            builder = builder
                .with_env("ADDRESSING_LOCALE", "en")
                .with_env("ADDRESSING_FALLBACK_LOCALE", "nl");
        }
        let app = builder.create();
        let service = app.resolve::<Addressing>().await;
        let default = if pinned { "Belgium" } else { "België" };
        assert_eq!(service.country_or_fail("BE")?.name(), default);
        app.scope(async || {
            laravel::lang::set_locale("fr");
            let name = if pinned { "Belgium" } else { "Belgique" };
            assert_eq!(service.country_or_fail("BE").expect("Belgium").name(), name);
            assert!(service.country_by_name(name).is_some());
            assert_eq!(
                service
                    .country_in_locale("BE", Some("zz"))
                    .expect("Belgium")
                    .name(),
                if pinned { "België" } else { "Belgique" }
            );
        })
        .await;
        app.scope(async || assert_eq!(service.country_or_fail("BE").expect("Belgium").name(), default))
            .await;
    }
    Ok(())
}
