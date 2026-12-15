use super::*;

#[test]
fn belgian_address_format_and_postal_codes() {
    let format = AddressFormatRepository::new().get("be").unwrap();
    assert_eq!(format.country_code(), "BE");
    assert_eq!(format.postal_code_pattern(), Some(r"\d{4}"));
    assert_eq!(format.postal_code_type(), Some(PostalCodeType::Postal));
    assert!(format.required_fields().contains(&AddressField::PostalCode));
    assert!(!format.used_fields().contains(&AddressField::AdministrativeArea));

    for code in ["1000", "1804", "1931", "2000", "4000", "7010", "8000", "9000"] {
        assert!(validate_postal_code("BE", None, code).unwrap(), "{code}");
    }
    for code in ["999", "10000", "ABCD", "١٠٠٠", "1000\n"] {
        assert!(!validate_postal_code("BE", None, code).unwrap(), "{code}");
    }
}

#[test]
fn belgian_display_format_in_four_locales() {
    let address = Address::default()
        .with_country_code("BE")
        .with_address_line1("Voorbeeldstraat 42")
        .with_locality("Brussel")
        .with_postal_code("1000");
    let formatter = DefaultFormatter::new();
    for (locale, country) in [
        ("en", "Belgium"),
        ("nl", "België"),
        ("fr-BE", "Belgique"),
        ("de", "Belgien"),
    ] {
        let options = DefaultFormatOptions {
            locale: locale.into(),
            html: false,
            ..Default::default()
        };
        assert_eq!(
            formatter.format(&address, &options).unwrap(),
            format!("Voorbeeldstraat 42\n1000 Brussel\n{country}"),
            "{locale}",
        );
    }
}

#[test]
fn benelux_and_brussels_zones() {
    let benelux = Zone::new(
        "benelux",
        "Benelux",
        ["BE", "NL", "LU"]
            .map(|code| ZoneTerritory::new(code).unwrap())
            .into(),
    )
    .unwrap();
    for code in ["BE", "NL", "LU"] {
        assert!(benelux.matches(&Address::default().with_country_code(code)));
    }
    assert!(!benelux.matches(&Address::default().with_country_code("FR")));

    let brussels = Zone::new(
        "brussels",
        "Brussels Capital",
        vec![
            ZoneTerritory::new("BE")
                .unwrap()
                .with_included_postal_codes("1000:1299"),
        ],
    )
    .unwrap();
    let belgium = Address::default().with_country_code("BE");
    for code in ["1000", "1299"] {
        assert!(brussels.matches(&belgium.clone().with_postal_code(code)));
    }
    for code in ["999", "1300", "8000"] {
        assert!(!brussels.matches(&belgium.clone().with_postal_code(code)));
    }
}

#[test]
fn postal_ranges_compare_numeric_values_without_expansion() {
    assert!(PostalCodeHelper::matches("0002", Some("0001:0003"), None));
    assert!(PostalCodeHelper::matches("0002", Some("3:1"), None));
    assert!(PostalCodeHelper::matches("0002", Some("2, 4"), None));
    assert!(!PostalCodeHelper::matches("2.5", Some("3:1"), None));
    assert!(PostalCodeHelper::matches("2.1", Some("1.1:3.1"), None));
    assert!(PostalCodeHelper::matches(
        "999999999999",
        Some("0:9223372036854775807"),
        None
    ));
    assert!(!PostalCodeHelper::matches(
        "9007199254740993",
        Some("9007199254740992"),
        None
    ));
    assert!(!PostalCodeHelper::matches(
        "9007199254740993",
        Some("0:9007199254740992"),
        None
    ));
}

#[test]
fn embedded_postal_patterns_compile() {
    let patterns = AddressFormatRepository::new().get_all().unwrap();
    for (country, format) in patterns {
        if let Some(pattern) = format.postal_code_pattern() {
            assert!(
                regex::bytes::RegexBuilder::new(pattern)
                    .unicode(false)
                    .build()
                    .is_ok(),
                "{country}: {pattern}"
            );
        }
    }
}

#[test]
fn address_builders_round_trip_all_fields() {
    let address = Address::default()
        .with_country_code("BE")
        .with_administrative_area("Area")
        .with_locality("Locality")
        .with_dependent_locality("Dependent locality")
        .with_postal_code("1000")
        .with_sorting_code("Sorting code")
        .with_address_line1("Line 1")
        .with_address_line2("Line 2")
        .with_address_line3("Line 3")
        .with_organization("Organization")
        .with_given_name("Jane")
        .with_additional_name("Alex")
        .with_family_name("Van Placeholder")
        .with_locale("nl-BE");
    assert_eq!(address.country_code(), "BE");
    assert_eq!(address.administrative_area(), "Area");
    assert_eq!(address.locality(), "Locality");
    assert_eq!(address.dependent_locality(), "Dependent locality");
    assert_eq!(address.postal_code(), "1000");
    assert_eq!(address.sorting_code(), "Sorting code");
    assert_eq!(address.address_line1(), "Line 1");
    assert_eq!(address.address_line2(), "Line 2");
    assert_eq!(address.address_line3(), "Line 3");
    assert_eq!(address.organization(), "Organization");
    assert_eq!(address.given_name(), "Jane");
    assert_eq!(address.additional_name(), "Alex");
    assert_eq!(address.family_name(), "Van Placeholder");
    assert_eq!(address.locale(), "nl-BE");

    let json = serde_json::to_value(&address).unwrap();
    assert_eq!(json.as_object().unwrap().len(), 14);
    assert_eq!(serde_json::from_value::<Address>(json).unwrap(), address);
    assert_eq!(serde_json::from_str::<Address>("{}").unwrap(), Address::default());
    assert_eq!(Address::default().locale(), "und");
}

#[test]
fn postal_regex_flags_and_slash_delimiters() {
    for (code, rule) in [
        ("ze1", "/ZE[0-9]/i"),
        ("111\n222", "/^222$/m"),
        ("11\n22", "/^11.22$/s"),
        (" 2", "/^[ #] 2$/x"),
        ("é7", r"/^\p{L}\d$/u"),
        ("7/8", r"/^7\/8$/"),
    ] {
        assert!(PostalCodeHelper::matches(code, Some(rule), None), "{rule}");
    }
    assert!(!PostalCodeHelper::matches("7/8", Some("/^7/8$/"), None));
}
