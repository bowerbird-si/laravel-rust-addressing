# Cookbook

End-to-end recipes for Belgian checkout validation, international UPU shipping labels, Benelux and VAT zone routing, and cascading dropdown endpoints.

## Recipe 1: Validate a Belgian or international checkout form

**Goal:** Validate a customer's country, optional state/province, and postal code in a Laravel for
Rust handler using `AddressingServiceProvider` and `#[laravel::input]`.

**Setup:** Register `AddressingServiceProvider` on your application.

```rust
use laravel::Application;
use laravel::http::{IntoResponse, Json, Response};
use laravel::validation::Valid;
use laravel_rust_addressing::{
    AddressingServiceProvider, AdministrativeAreaRule, CountryRule, PostalCodeRule,
};

#[laravel::input]
#[validate(anyone)]
struct CheckoutAddressInput {
    #[validate(required, CountryRule::new())]
    country: String,
    #[validate(AdministrativeAreaRule::new())]
    state: String,
    #[validate(required, PostalCodeRule::new())]
    postal_code: String,
}

async fn save_address(Valid(input): Valid<CheckoutAddressInput>) -> Response {
    Json(serde_json::json!({
        "country": input.country,
        "state": input.state,
        "postal_code": input.postal_code,
    }))
    .into_response()
}

fn app() -> laravel::foundation::ApplicationBuilder {
    Application::configure()
        .with_providers(|providers| {
            providers.add(AddressingServiceProvider);
        })
        .with_services(|app| {
            app.routing().routes(|route| {
                route.post("/checkout/address", save_address);
            });
        })
}
```

**How it works and pitfalls:** For Belgium (`BE`), `AdministrativeAreaRule` passes because Belgium
has no predefined subdivisions in `commerceguys/addressing`, while `PostalCodeRule` enforces the
4-digit Belgian pattern `\d{4}`. For exact Statbel Belgian postcode-to-municipality verification
(rejecting unassigned 4-digit numbers such as `0000` or `9999`), combine with
[laravel-rust-belgian-postcodes](https://oss.bowerbird.si/belgian-postcodes/).

## Recipe 2: Print domestic and international UPU shipping labels

**Goal:** Format parcels originating from a Belgian warehouse so domestic Belgian labels omit the
country line while cross-border labels add the postal prefix (where required) and bilingual country
name.

**Setup:** Shown with `laravel_rust_addressing::core::*`. When depending on
`laravel-rust-addressing-core` directly without Laravel, replace `laravel_rust_addressing::core`
with `laravel_rust_addressing_core`.

```rust
use laravel_rust_addressing::core::{
    Address, Error, PostalLabelFormatOptions, PostalLabelFormatter,
};

fn build_shipping_label(
    destination: &Address,
    warehouse_country: &str,
    warehouse_locale: &str,
) -> Result<String, Error> {
    let mut options = PostalLabelFormatOptions::default();
    options.origin_country = warehouse_country.to_owned();
    options.display.locale = warehouse_locale.to_owned();
    PostalLabelFormatter::new().format(destination, &options)
}

fn format_sample_labels() -> Result<(String, String), Error> {
    let domestic_be = Address::default()
        .with_country_code("BE")
        .with_given_name("Jane")
        .with_family_name("Van Placeholder")
        .with_address_line1("Voorbeeldstraat 42")
        .with_postal_code("1000")
        .with_locality("Brussel");

    let finland = Address::default()
        .with_country_code("FI")
        .with_given_name("Aino")
        .with_family_name("Esimerkki")
        .with_address_line1("Esimerkkikatu 5")
        .with_postal_code("00100")
        .with_locality("Helsinki");

    let domestic = build_shipping_label(&domestic_be, "BE", "nl")?;
    let international = build_shipping_label(&finland, "BE", "en")?;
    Ok((domestic, international))
}
```

**How it works and pitfalls:** `domestic` omits `"België"` and uppercases `"BRUSSEL"`.
`international` prepends Finland's `"FI-"` prefix (`FI-00100 HELSINKI`) and appends `"FINLAND"`.
Always set `options.origin_country`; leaving it empty returns `Error::EmptyOrigin`.

## Recipe 3: Route shipping rates with Benelux and postal-code exclusion zones

**Goal:** Assign a shipping tier by checking zones in priority order: Brussels same-day courier,
Benelux standard, and German VAT (including Austrian exclaves `6691` and `6991`–`6993`).

**Setup:** Shown with `laravel_rust_addressing::core::*`. When depending on
`laravel-rust-addressing-core` directly without Laravel, replace `laravel_rust_addressing::core`
with `laravel_rust_addressing_core`.

```rust
use laravel_rust_addressing::core::{Address, Error, Zone, ZoneTerritory};

fn select_shipping_tier(address: &Address) -> Result<&'static str, Error> {
    let brussels_same_day = Zone::new(
        "be_brussels",
        "Brussels Capital",
        vec![ZoneTerritory::new("BE")?.with_included_postal_codes("1000:1299")],
    )?;
    let benelux = Zone::new(
        "benelux",
        "Benelux",
        vec![
            ZoneTerritory::new("BE")?,
            ZoneTerritory::new("NL")?,
            ZoneTerritory::new("LU")?,
        ],
    )?;
    let german_vat = Zone::new(
        "german_vat",
        "German VAT",
        vec![
            ZoneTerritory::new("DE")?,
            ZoneTerritory::new("AT")?.with_included_postal_codes("6691, 6991:6993"),
        ],
    )?;

    if brussels_same_day.matches(address) {
        Ok("brussels-same-day")
    } else if benelux.matches(address) {
        Ok("benelux-standard")
    } else if german_vat.matches(address) {
        Ok("german-vat")
    } else {
        Ok("international")
    }
}
```

**How it works and pitfalls:** `ZoneTerritory` compares `country_code` case-sensitively (always
store uppercase ISO codes such as `"BE"` on `Address`). Numeric postal-code ranges (`1000:1299`)
are evaluated directly without expanding intermediate integers into memory.

## Recipe 4: Mount the JSON dropdown routes under a custom prefix

**Goal:** Disable the default `/galahad/addressing` routes and mount them at `/api/geo/countries`
and `/api/geo/countries/{country_code}/administrative-areas`.

**Setup:** Configure `AddressingConfig::routes_enabled = false` and call
`routes::register_routes`.

```rust
use laravel::Application;
use laravel_rust_addressing::{
    AddressingConfig, AddressingServiceProvider, routes::register_routes,
};

fn build_geo_api() -> laravel::foundation::ApplicationBuilder {
    Application::configure()
        .with_providers(|providers| {
            providers.add(AddressingServiceProvider);
        })
        .with_config(|config, _env| {
            config.section_mut::<AddressingConfig>().routes_enabled = false;
        })
        .with_services(|app| {
            register_routes(app, "api/geo");
        })
}
```

**How it works and pitfalls:** Requests to `/api/geo/countries?locale=nl` return countries in Dutch
CLDR collation order. Requests to `/api/geo/countries/us/administrative-areas` return `"States"`
and all US states, while `/api/geo/countries/be/administrative-areas` returns an empty `options`
object because Belgium has no predefined subdivisions.
