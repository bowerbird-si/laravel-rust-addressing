//! Compiles and asserts the code snippets shown in README.md, docs/*.md and docs/home.toml.

use laravel::Application;
use laravel::http::{IntoResponse, Json, Response};
use laravel::validation::Valid;
use laravel_rust_addressing::core::{
    Address, AddressField, AddressFormatHelper, AddressFormatRepository, AddressValidationOptions,
    CountryRepository, DefaultFormatOptions, DefaultFormatter, Error, FieldOverride, FieldOverrides,
    PostalLabelFormatOptions, PostalLabelFormatter, SubdivisionRepository, SubdivisionUpdater, Zone,
    ZoneTerritory, validate_address, validate_country,
};
use laravel_rust_addressing::routes::register_routes;
use laravel_rust_addressing::{
    Addressing, AddressingConfig, AddressingServiceProvider, AdministrativeAreaCodeRule,
    AdministrativeAreaRule, CountryCodeRule, CountryRule, PostalCodeRule,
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

async fn save_address(Valid(input): Valid<CheckoutAddressInput>) -> Response {
    Json(serde_json::json!({
        "country": input.country,
        "state": input.state,
        "postal_code": input.postal_code,
    }))
    .into_response()
}

#[test]
fn formatting_and_zones_guide_snippets() {
    let repo = CountryRepository::new();
    let belgium = repo.get("BE", Some("nl-BE")).unwrap();
    assert_eq!(belgium.name(), "België");
    assert_eq!(belgium.locale(), "nl");
    assert_eq!(belgium.three_letter_code(), Some("BEL"));
    assert_eq!(belgium.currency_code(), Some("EUR"));
    assert_eq!(belgium.timezones(), &["Europe/Brussels"]);

    let format = AddressFormatRepository::new().get("BE").unwrap();
    assert_eq!(format.postal_code_pattern(), Some(r"\d{4}"));
    assert!(format.required_fields().contains(&AddressField::PostalCode));

    let overrides = FieldOverrides::new([
        (AddressField::Organization, FieldOverride::Required),
        (AddressField::AddressLine2, FieldOverride::Hidden),
        (AddressField::AddressLine3, FieldOverride::Hidden),
        (AddressField::PostalCode, FieldOverride::Optional),
    ]);
    let required = AddressFormatHelper::required_fields(&format, &overrides);
    assert!(required.contains(&AddressField::Organization));
    assert!(!required.contains(&AddressField::PostalCode));

    let subs = SubdivisionRepository::new();
    let tokyo = subs.get("13", &["JP"]).unwrap().expect("Tokyo exists");
    assert_eq!(tokyo.name(), "Tokyo");
    assert_eq!(tokyo.local_name(), Some("東京都"));
    assert_eq!(SubdivisionUpdater::update_value("JP", "Tokyo").unwrap(), "13");
    assert_eq!(SubdivisionUpdater::update_value("IN", "OR").unwrap(), "OD");

    let address = Address::default()
        .with_country_code("BE")
        .with_organization("Example Logistics NV")
        .with_given_name("Jane")
        .with_family_name("Van Placeholder")
        .with_address_line1("Voorbeeldstraat 42")
        .with_postal_code("1000")
        .with_locality("Brussel");

    let mut display_opts = DefaultFormatOptions::default();
    display_opts.html = false;
    display_opts.locale = "nl".into();
    let formatted = DefaultFormatter::new().format(&address, &display_opts).unwrap();
    assert!(formatted.ends_with("1000 Brussel\nBelgië"));

    let liege = Address::default()
        .with_country_code("BE")
        .with_address_line1("Rue de l'Exemple 17")
        .with_postal_code("4000")
        .with_locality("Liège");
    let mut postal_opts = PostalLabelFormatOptions::default();
    postal_opts.origin_country = "FR".into();
    postal_opts.display.locale = "fr".into();
    let label = PostalLabelFormatter::new().format(&liege, &postal_opts).unwrap();
    assert_eq!(label, "Rue de l'Exemple 17\n4000 LIÈGE\nBELGIQUE - BELGIUM");

    let german_vat = Zone::new(
        "german_vat",
        "German VAT",
        vec![
            ZoneTerritory::new("DE").unwrap(),
            ZoneTerritory::new("AT")
                .unwrap()
                .with_included_postal_codes("6691, 6991:6993"),
        ],
    )
    .unwrap();
    assert!(
        german_vat.matches(
            &Address::default()
                .with_country_code("AT")
                .with_postal_code("6992")
        )
    );
    assert!(
        !german_vat.matches(
            &Address::default()
                .with_country_code("AT")
                .with_postal_code("1010")
        )
    );
}

#[test]
fn cookbook_shipping_labels_and_zones() -> Result<(), Error> {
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

    let mut dom_opts = PostalLabelFormatOptions::default();
    dom_opts.origin_country = "BE".into();
    dom_opts.display.locale = "nl".into();
    let domestic = PostalLabelFormatter::new().format(&domestic_be, &dom_opts)?;
    assert!(!domestic.contains("BELGI"));
    assert!(domestic.contains("1000 BRUSSEL"));

    let mut intl_opts = PostalLabelFormatOptions::default();
    intl_opts.origin_country = "BE".into();
    intl_opts.display.locale = "en".into();
    let international = PostalLabelFormatter::new().format(&finland, &intl_opts)?;
    assert!(international.contains("FI-00100 HELSINKI"));
    assert!(international.ends_with("FINLAND"));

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
    assert!(brussels_same_day.matches(&domestic_be));
    assert!(benelux.matches(&Address::default().with_country_code("NL")));
    assert!(!benelux.matches(&finland));
    Ok(())
}

#[test]
fn validation_and_migration_snippets() {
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

    let addressing = Addressing::new();
    let usa = addressing.country_or_fail("US").unwrap();
    let state = usa.administrative_area_or_fail("CA").unwrap();
    assert_eq!(state.name(), "California");
    assert_eq!(
        usa.administrative_areas()
            .to_select_array()
            .get("CA")
            .map(String::as_str),
        Some("California")
    );

    let _checkout_app = Application::configure()
        .with_providers(|providers| {
            providers.add(AddressingServiceProvider);
        })
        .with_services(|app| {
            app.routing().routes(|route| {
                route.post("/checkout/address", save_address);
            });
        });

    let _custom_geo_app = Application::configure()
        .with_providers(|providers| {
            providers.add(AddressingServiceProvider);
        })
        .with_config(|config, _env| {
            config.section_mut::<AddressingConfig>().routes_enabled = false;
        })
        .with_services(|app| {
            register_routes(app, "api/geo");
        });

    let _ = std::any::type_name::<OrderAddressInput>();
}
