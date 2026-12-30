# Validation and routes

Validate countries, administrative areas, postal codes and full addresses in Laravel for Rust 0.7, configure locales and messages, and serve the built-in JSON dropdown routes.

## Configuration

`AddressingServiceProvider` registers `AddressingConfig` and reads four settings:

| Field | Environment variable | Default | Purpose |
| --- | --- | --- | --- |
| `routes_enabled` | `ADDRESSING_ROUTES_ENABLED` | `true` | Automatically register both JSON routes |
| `routes_prefix` | `ADDRESSING_ROUTES_PREFIX` | `"galahad/addressing"` | URL prefix for both JSON routes |
| `locale` | `ADDRESSING_LOCALE` | Request language | Default locale for `Addressing` and validation messages |
| `fallback_locale` | `ADDRESSING_FALLBACK_LOCALE` | Application fallback | Fallback locale when `locale` has no country table |

Override settings in code during application setup:

```rust
use laravel::Application;
use laravel_rust_addressing::{AddressingConfig, AddressingServiceProvider};

let _builder = Application::configure()
    .with_providers(|providers| {
        providers.add(AddressingServiceProvider);
    })
    .with_config(|config, _env| {
        let addressing = config.section_mut::<AddressingConfig>();
        addressing.routes_prefix = "api/addressing".into();
        addressing.locale = "nl".into();
    });
```

## Laravel validation rules

All seven rules from `galahad/laravel-addressing` implement `laravel::validation::ValidationRule`
and convert into `laravel::validation::Rule`. Each rule also exposes a direct `.passes(...)` method
for unit tests or non-HTTP validation.

| Rust rule | PHP rule | What it accepts |
| --- | --- | --- |
| `CountryRule` | `country` | 2-letter ISO/CLDR code or localized country name (case-insensitive) |
| `CountryCodeRule` | `country_code` | 2-letter ISO/CLDR code (case-insensitive) |
| `CountryNameRule` | `country_name` | Localized country name (case-insensitive) |
| `AdministrativeAreaRule` | `administrative_area` | Subdivision code or name for the sibling country field |
| `AdministrativeAreaCodeRule` | `administrative_area_code` | Subdivision code for the sibling country field |
| `AdministrativeAreaNameRule` | `administrative_area_name` | Subdivision name for the sibling country field |
| `PostalCodeRule` | `postal_code` | Postal code matching the country or subdivision regex pattern |

### Cross-field resolution

- Administrative-area rules look up the sibling field named `"country"` by default. Call
  `.country_field("shipping_country")` to read another field, or `.country("US")` to pin a fixed
  country code. If the resolved country has no predefined administrative areas (such as `BE`), the
  rule passes. If the country field is missing or unknown, the rule fails.
- `PostalCodeRule` reads `"country"` by default (override with `.country_field(...)`) and tries
  `"administrative_area"`, `"state"`, and `"province"` in order for the subdivision field (override
  with `.administrative_area_field(...)`). If the postal code is empty and optional in that country's
  format (such as `IE`), or if the country has no postal-code pattern, the rule passes.

```rust
use laravel_rust_addressing::{
    AdministrativeAreaCodeRule, CountryCodeRule, PostalCodeRule,
};

#[laravel::input]
#[validate(anyone)]
struct OrderAddressInput {
    #[validate(required, CountryCodeRule::new())]
    country_code: String,
    #[validate(AdministrativeAreaCodeRule::new().country_field("country_code"))]
    state: String,
    #[validate(
        required,
        PostalCodeRule::new()
            .country_field("country_code")
            .administrative_area_field("state")
    )]
    postal_code: String,
}
```

### Validation messages (`en` and `pt-br`)

The `translations` module provides the upstream English (`en`) and Brazilian Portuguese (`pt-br`)
validation message templates, substituting `:attribute` and `:type` (for example `state`, `province`,
`zip`, or `postal code`). A locale whose canonical form is `pt-BR` (such as `pt-br` or `pt_BR`,
case-insensitive) uses the Portuguese messages; all other locales fall back to English.

## Core address validation

When validating a complete `Address` struct outside Laravel forms (matching
`commerceguys/addressing`'s `CountryConstraint` and `AddressFormatConstraint`), call
`core::validate_country` and `core::validate_address`:

```rust
use laravel_rust_addressing::core::{
    Address, AddressField, AddressFormatRepository, AddressValidationOptions, CountryRepository,
    SubdivisionRepository, validate_address, validate_country,
};

let countries = CountryRepository::new();
assert!(validate_country(&countries, "BE"));
assert!(!validate_country(&countries, "XX"));

let bad = Address::default()
    .with_country_code("BE")
    .with_given_name("Jane")
    .with_family_name("Van Placeholder")
    .with_address_line1("Voorbeeldstraat 42")
    .with_locality("Brussel")
    .with_postal_code("999");

let violations = validate_address(
    &AddressFormatRepository::new(),
    &SubdivisionRepository::new(),
    &bad,
    &AddressValidationOptions::default(),
);
assert_eq!(violations.len(), 1);
assert_eq!(violations[0].field(), Some(AddressField::PostalCode));
```

## JSON routes

When `routes_enabled` is `true`, `AddressingServiceProvider` mounts two `GET` routes under
`/{routes_prefix}`:

### `GET /{prefix}/countries`

Accepts an optional `?locale=` query parameter (for example `?locale=nl` or `?locale=fr-BE`).
Returns `200 OK` with keys in the resolved locale's CLDR collation order:

```json
{
  "label": "Countries",
  "options": {
    "AF": "Afghanistan",
    "BE": "Belgium",
    "US": "United States"
  }
}
```

### `GET /{prefix}/countries/{country_code}/administrative-areas`

Accepts an optional `?locale=` query parameter. Returns `200 OK` with a pluralized, title-cased
`label` derived from the country's `administrative_area_type` (defaulting to `"States"` when the
country has no administrative areas, such as `BE`), the exact path `country_code`, and `options`
(always a JSON object, `{}` when empty):

```json
{
  "label": "States",
  "country_code": "us",
  "options": {
    "AL": "Alabama",
    "CA": "California",
    "WY": "Wyoming"
  }
}
```

If `{country_code}` does not exist, the endpoint returns `404 Not Found`:

```json
{
  "message": "No country found for code 'xx'"
}
```

To mount the routes yourself (for example with custom middleware), set
`ADDRESSING_ROUTES_ENABLED=false` and call `laravel_rust_addressing::routes::register_routes(app, "addresses")`.
