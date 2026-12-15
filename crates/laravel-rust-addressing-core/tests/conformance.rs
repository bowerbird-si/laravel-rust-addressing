//! Comparisons with the committed PHP oracle for the framework-free API.

use laravel_rust_addressing_core::{
    Address, AddressFormatHelper, AddressFormatRepository, AddressValidationOptions, Country,
    CountryRepository, DefaultFormatOptions, DefaultFormatter, Error, FieldOverrides, HtmlAttributeValue,
    Locale, PostalCodeHelper, PostalLabelFormatOptions, PostalLabelFormatter, SubdivisionRepository,
    SubdivisionUpdater, Zone, ZoneTerritory, validate_address, validate_country,
};
use serde_json::{Value, json};
use std::fmt::Debug;

struct Case<'a> {
    id: &'a str,
    data: &'a Value,
}

impl<'a> Case<'a> {
    fn string(&self, key: &str) -> &'a str {
        self.optional(key)
            .unwrap_or_else(|| panic!("{}: missing string {key}", self.id))
    }

    fn optional(&self, key: &str) -> Option<&'a str> {
        self.data[key].as_str()
    }

    fn strings(&self, key: &str) -> Vec<&'a str> {
        self.data[key]
            .as_array()
            .unwrap_or_else(|| panic!("{}: missing array {key}", self.id))
            .iter()
            .map(|value| {
                value
                    .as_str()
                    .unwrap_or_else(|| panic!("{}: non-string in {key}", self.id))
            })
            .collect()
    }

    fn result<T>(&self, result: Result<T, impl Debug>) -> T {
        result.unwrap_or_else(|error| panic!("{}: {error:?}", self.id))
    }

    fn address(&self) -> Address {
        self.result(serde_json::from_value(self.data["address"].clone()))
    }

    fn overrides(&self) -> FieldOverrides {
        FieldOverrides::new(
            self.data["overrides"]
                .as_object()
                .into_iter()
                .flatten()
                .map(|(field, value)| {
                    let value = value
                        .as_str()
                        .unwrap_or_else(|| panic!("{}: non-string override", self.id));
                    (self.result(field.parse()), self.result(value.parse()))
                }),
        )
    }

    fn check(&self, actual: Value, expected: &Value) {
        assert_eq!(&actual, expected, "{}", self.id);
    }

    fn expected(&self, actual: Value) {
        self.check(actual, &self.data["expected"]);
    }

    fn outcome(&self, actual: Result<Value, Error>) {
        let value = match actual {
            Ok(value) => json!({"ok": true, "value": value}),
            Err(error) => {
                let exception = match error {
                    Error::UnknownCountry(_) => r"CommerceGuys\Addressing\Exception\UnknownCountryException",
                    Error::UnknownLocale(_) => r"CommerceGuys\Addressing\Exception\UnknownLocaleException",
                    Error::EmptyOrigin => "InvalidArgumentException",
                    _ => panic!("{}: unexpected error {error:?}", self.id),
                };
                json!({"ok": false, "exception": exception, "message": error.to_string()})
            }
        };
        self.expected(value);
    }

    fn list_summary<T: serde::Serialize>(&self, list: &[T], last: usize) {
        self.check(json!(list.len()), &self.data["count"]);
        self.check(json!(&list[..list.len().min(5)]), &self.data["first_five"]);
        self.check(
            json!(&list[list.len().saturating_sub(last)..]),
            &self.data[format!("last_{}", if last == 3 { "three" } else { "five" })],
        );
    }
}

fn for_cases(name: &str, fixture: &str, check: fn(&Case<'_>)) {
    let document: Value = serde_json::from_str(fixture).unwrap_or_else(|error| panic!("{name}: {error}"));
    let cases = document["cases"]
        .as_array()
        .unwrap_or_else(|| panic!("{name}: missing cases"));
    assert!(!cases.is_empty(), "{name}: empty fixture");
    for data in cases {
        let id = data["id"]
            .as_str()
            .unwrap_or_else(|| panic!("{name}: missing id for {data}"));
        check(&Case { id, data });
    }
}

#[test]
fn locales_match_php_fixtures() {
    for_cases(
        "locales",
        include_str!("../../../conformance/fixtures/locales.json"),
        locale_case,
    );
}

#[test]
fn countries_match_php_fixtures() {
    for_cases(
        "countries",
        include_str!("../../../conformance/fixtures/countries.json"),
        country_case,
    );
}

#[test]
fn address_formats_match_php_fixtures() {
    for_cases(
        "address_formats",
        include_str!("../../../conformance/fixtures/address_formats.json"),
        address_format_case,
    );
}

#[test]
fn subdivisions_match_php_fixtures() {
    for_cases(
        "subdivisions",
        include_str!("../../../conformance/fixtures/subdivisions.json"),
        subdivision_case,
    );
}

#[test]
fn formatters_match_php_fixtures() {
    for_cases(
        "formatters",
        include_str!("../../../conformance/fixtures/formatters.json"),
        formatter_case,
    );
}

#[test]
fn zones_match_php_fixtures() {
    for_cases(
        "zones",
        include_str!("../../../conformance/fixtures/zones.json"),
        zone_case,
    );
}

#[test]
fn validation_matches_php_fixtures() {
    for_cases(
        "validation",
        include_str!("../../../conformance/fixtures/validation.json"),
        validation_case,
    );
}

fn locale_case(case: &Case<'_>) {
    let op = case.string("op");
    let actual = match op {
        "canonicalize" => json!(Locale::canonicalize(case.string("input"))),
        "replace_alias" => json!(Locale::replace_alias(case.string("input"))),
        "parent" => json!(Locale::parent(case.string("input"))),
        "candidates" => json!(Locale::candidates(
            case.string("locale"),
            case.optional("fallback")
        )),
        "match" => json!(Locale::matches(case.string("first"), case.string("second"))),
        "match_candidates" => json!(Locale::match_candidates(
            case.optional("first"),
            case.optional("second")
        )),
        "resolve" => {
            case.outcome(
                Locale::resolve(
                    &case.strings("available"),
                    case.string("locale"),
                    case.optional("fallback"),
                )
                .map(|locale| json!(locale)),
            );
            return;
        }
        _ => panic!("{}: unknown locale operation {op}", case.id),
    };
    case.expected(actual);
}

fn country_summary(country: &Country) -> Value {
    json!({
        "country_code": country.country_code(),
        "name": country.name(),
        "three_letter_code": country.three_letter_code(),
        "numeric_code": country.numeric_code(),
        "currency_code": country.currency_code(),
    })
}

fn country_case(case: &Case<'_>) {
    let repository = CountryRepository::new();
    let locale = case.optional("locale");
    match case.string("op") {
        "get" => case.outcome(
            repository
                .get(case.string("country_code"), locale)
                .map(|country| {
                    let mut value = country_summary(&country);
                    value["locale"] = json!(country.locale());
                    value["timezones"] = json!(country.timezones());
                    value
                }),
        ),
        "get_list" => {
            let list = case.result(repository.get_list(locale));
            case.list_summary(&list, 5);
            let sample = case.data["sample"]
                .as_object()
                .unwrap_or_else(|| panic!("{}: missing sample", case.id));
            for (key, expected) in sample {
                let name = list.iter().find(|(code, _)| code == key).map(|(_, name)| name);
                case.check(json!(name), expected);
            }
        }
        "get_all_summary" => {
            let countries = case.result(repository.get_all(locale));
            case.check(json!(countries.len()), &case.data["count"]);
            case.check(
                json!(countries.first().map(Country::country_code)),
                &case.data["first_code"],
            );
            case.check(
                json!(countries.last().map(Country::country_code)),
                &case.data["last_code"],
            );
            let be = countries.iter().find(|country| country.country_code() == "BE");
            case.check(json!(be.map(country_summary)), &case.data["be"]);
        }
        other => panic!("{}: unknown country operation {other}", case.id),
    }
}

fn address_format_case(case: &Case<'_>) {
    let repository = AddressFormatRepository::new();
    let op = case.string("op");
    if op == "get_all_summary" {
        let all = case.result(repository.get_all());
        case.check(json!(all.len()), &case.data["count"]);
        case.check(json!(all.keys().collect::<Vec<_>>()), &case.data["codes"]);
        for code in ["BE", "US", "JP", "GB"] {
            assert_eq!(
                all.get(code),
                Some(&case.result(repository.get(code))),
                "{}: format mismatch for {code}",
                case.id
            );
        }
        return;
    }
    let format = case.result(repository.get(case.string("country_code")));
    let actual = match op {
        "get" => {
            let defaults = if format.default_values().is_empty() {
                json!([])
            } else {
                json!(format.default_values())
            };
            json!({
                "country_code": format.country_code(),
                "locale": format.locale(),
                "format": format.format(),
                "local_format": format.local_format(),
                "used_fields": format.used_fields(),
                "used_subdivision_fields": format.used_subdivision_fields(),
                "subdivision_data_fields": format.subdivision_data_fields(),
                "subdivision_depth": format.subdivision_depth(),
                "required_fields": format.required_fields(),
                "uppercase_fields": format.uppercase_fields(),
                "default_values": defaults,
                "administrative_area_type": format.administrative_area_type(),
                "locality_type": format.locality_type(),
                "dependent_locality_type": format.dependent_locality_type(),
                "postal_code_type": format.postal_code_type(),
                "postal_code_pattern": format.postal_code_pattern(),
                "postal_code_prefix": format.postal_code_prefix(),
            })
        }
        "grouped_fields" => json!(AddressFormatHelper::grouped_fields(
            format.format(),
            Some(&case.overrides())
        )),
        "required_fields" => json!(AddressFormatHelper::required_fields(&format, &case.overrides())),
        _ => panic!("{}: unknown address format operation {op}", case.id),
    };
    case.expected(actual);
}

fn subdivision_case(case: &Case<'_>) {
    let repository = SubdivisionRepository::new();
    match case.string("op") {
        "get" => {
            let subdivision =
                case.result(repository.get(case.string("subdivision_id"), &case.strings("parents")));
            case.expected(json!(subdivision.map(|item| json!({
                "country_code": item.country_code(),
                "parent_id": case.result(item.parent()).as_ref().map(|parent| parent.id()),
                "id": item.id(),
                "code": item.code(),
                "local_code": item.local_code(),
                "name": item.name(),
                "local_name": item.local_name(),
                "locale": item.locale(),
                "postal_code_pattern": item.postal_code_pattern(),
                "has_children": item.has_children(),
                "children_count": case.result(item.children()).len(),
            }))));
            if let Some(subdivision) = subdivision {
                case.check(
                    json!(subdivision.parent_id()),
                    &case.data["expected"]["parent_id"],
                );
            }
        }
        "get_list" => {
            let list = case.result(repository.get_list(&case.strings("parents"), case.optional("locale")));
            case.list_summary(&list, 3);
            let all = case.result(repository.get_all(&case.strings("parents")));
            assert_eq!(
                all.iter().map(|item| item.id()).collect::<Vec<_>>(),
                list.iter().map(|item| item.0.as_str()).collect::<Vec<_>>(),
                "{}",
                case.id
            );
        }
        "update_value" => case.expected(json!(case.result(SubdivisionUpdater::update_value(
            case.string("country_code"),
            case.string("value")
        )))),
        other => panic!("{}: unknown subdivision operation {other}", case.id),
    }
}

fn formatter_case(case: &Case<'_>) {
    let mut display = DefaultFormatOptions::default();
    let mut postal = PostalLabelFormatOptions::default();
    let formatter = case.string("formatter");
    if formatter == "postal_label" {
        display = postal.display;
    }
    let options = &case.data["options"];
    if let Some(value) = options["locale"].as_str() {
        display.locale = value.to_owned();
    }
    if let Some(value) = options["html"].as_bool() {
        display.html = value;
    }
    if let Some(value) = options["html_tag"].as_str() {
        display.html_tag = value.to_owned();
    }
    if let Some(attributes) = options["html_attributes"].as_object() {
        display.html_attributes = attributes
            .iter()
            .map(|(key, value)| {
                let value = match value {
                    Value::String(value) => HtmlAttributeValue::Single(value.clone()),
                    Value::Array(values) => HtmlAttributeValue::List(
                        values
                            .iter()
                            .map(|value| {
                                value
                                    .as_str()
                                    .unwrap_or_else(|| panic!("{}: non-string HTML attribute", case.id))
                                    .to_owned()
                            })
                            .collect(),
                    ),
                    _ => panic!("{}: invalid HTML attribute", case.id),
                };
                (key.clone(), value)
            })
            .collect();
    }
    let address = case.address();
    let result = match formatter {
        "default" => DefaultFormatter::new().format(&address, &display),
        "postal_label" => {
            postal.display = display;
            postal.origin_country = options["origin_country"].as_str().unwrap_or_default().into();
            PostalLabelFormatter::new().format(&address, &postal)
        }
        _ => panic!("{}: unknown formatter {formatter}", case.id),
    };
    case.outcome(result.map(|output| json!(output)));
}

fn zone_case(case: &Case<'_>) {
    let matches = match case.string("op") {
        "postal_code_match" => PostalCodeHelper::matches(
            case.string("postal_code"),
            case.optional("include_rule"),
            case.optional("exclude_rule"),
        ),
        "zone_match" => {
            let zone = &case.data["zone"];
            let string = |value: &Value| value.as_str().unwrap_or_default().to_owned();
            let territories = zone["territories"]
                .as_array()
                .unwrap_or_else(|| panic!("{}: missing territories", case.id));
            let territories = territories
                .iter()
                .map(|value| {
                    case.result(ZoneTerritory::new(string(&value["country_code"])))
                        .with_administrative_area(string(&value["administrative_area"]))
                        .with_locality(string(&value["locality"]))
                        .with_dependent_locality(string(&value["dependent_locality"]))
                        .with_included_postal_codes(string(&value["included_postal_codes"]))
                        .with_excluded_postal_codes(string(&value["excluded_postal_codes"]))
                })
                .collect();
            let zone = case.result(Zone::new(
                string(&zone["id"]),
                string(&zone["label"]),
                territories,
            ));
            zone.matches(&case.address())
        }
        other => panic!("{}: unknown zone operation {other}", case.id),
    };
    case.expected(json!(matches));
}

fn validation_case(case: &Case<'_>) {
    let valid = match case.string("op") {
        "country_constraint" => {
            let valid = validate_country(&CountryRepository::new(), case.string("country_code"));
            case.check(json!(usize::from(!valid)), &case.data["violation_count"]);
            valid
        }
        "address_format_constraint" => {
            let mut options = AddressValidationOptions::default();
            assert!(
                options.validate_postal_code,
                "{}: default validate_postal_code must be true",
                case.id
            );
            options.field_overrides = case.overrides();
            let validate_postal = case.data["validate_postal_code"]
                .as_bool()
                .unwrap_or_else(|| panic!("{}: missing validate_postal_code", case.id));
            if !validate_postal {
                options.validate_postal_code = false;
            }
            let violations = validate_address(
                &AddressFormatRepository::new(),
                &SubdivisionRepository::new(),
                &case.address(),
                &options,
            );
            let serialized: Vec<_> = violations
                .iter()
                .map(|violation| json!({"field": violation.field(), "message": violation.message()}))
                .collect();
            case.check(json!(serialized), &case.data["violations"]);
            violations.is_empty()
        }
        other => panic!("{}: unknown validation operation {other}", case.id),
    };
    case.check(json!(valid), &case.data["valid"]);
}
