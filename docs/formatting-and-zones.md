# Formatting and zones

Look up countries, address formats and hierarchical subdivisions, format display or postal-label addresses, and match addresses to shipping or tax zones.

## Countries and locales

`CountryRepository` embeds 256 CLDR countries with translations across 148 locales. Country lists
preserve CLDR collation order for the resolved locale, and `Locale::resolve` walks CLDR aliases
(`zh-CN` -> `zh-Hans-CN`, `no` -> `nb`) and parent chains (`nl-BE` -> `nl`, `en-BE` -> `en-150` ->
`en-001` -> `en`):

```rust
use laravel_rust_addressing::core::CountryRepository;

let repo = CountryRepository::new();
let belgium = repo.get("BE", Some("nl-BE"))?;
assert_eq!(belgium.name(), "België");
assert_eq!(belgium.locale(), "nl");
assert_eq!(belgium.three_letter_code(), Some("BEL"));
assert_eq!(belgium.currency_code(), Some("EUR"));
assert_eq!(belgium.timezones(), &["Europe/Brussels"]);
```

Unknown country codes return `core::Error::UnknownCountry(code)`. Unknown locales without a
matching fallback return `core::Error::UnknownLocale(locale)`.

## Address formats and field overrides

`AddressFormatRepository::get` returns a country's `AddressFormat`, merging missing properties from
the generic `ZZ` format (unknown codes fall back to `ZZ` while preserving the requested uppercase
country code). Use `AddressFormatHelper` with `FieldOverrides` to hide fields or mark optional
fields required when generating forms:

```rust
use laravel_rust_addressing::core::{
    AddressField, AddressFormatHelper, AddressFormatRepository, FieldOverride, FieldOverrides,
};

let format = AddressFormatRepository::new().get("BE")?;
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
```

## Subdivisions and `SubdivisionUpdater`

`SubdivisionRepository` stores 549 subdivision groups across 66 countries with up to three levels
(`administrativeArea` -> `locality` -> `dependentLocality`). Use `get_list(parents, locale)` to get
Latin or local-script names depending on whether the locale matches the subdivision's script:

```rust
use laravel_rust_addressing::core::{SubdivisionRepository, SubdivisionUpdater};

let subs = SubdivisionRepository::new();
let tokyo = subs.get("13", &["JP"])?.expect("Tokyo exists");
assert_eq!(tokyo.name(), "Tokyo");
assert_eq!(tokyo.local_name(), Some("東京都"));

// Migrate legacy 1.x subdivision values to v2.4.0 ISO codes.
assert_eq!(SubdivisionUpdater::update_value("JP", "Tokyo")?, "13");
assert_eq!(SubdivisionUpdater::update_value("IN", "OR")?, "OD");
```

Countries without predefined subdivisions (such as Belgium, `BE`) return `None` from `get` and an
empty list from `get_all` and `get_list`.

## `DefaultFormatter`

`DefaultFormatter` formats an `Address` for display and appends (or prepends for major-to-minor
local scripts such as Japanese and Chinese) the localized country name.

- By default `html = true`, wrapping the output in `<p translate="no">...</p>` with `<span class="...">`
  elements, `<br>` line breaks, and HTML-escaped values (`&`, `"`, `'`, `<`, `>`).
- With `html = false`, values are stripped of HTML tags and joined by `\n`.
- When `Locale::match_candidates(format.locale, address.locale)` is true and the country defines a
  `local_format`, `DefaultFormatter` switches to `local_format` and local subdivision codes.

```rust
use laravel_rust_addressing::core::{Address, DefaultFormatOptions, DefaultFormatter};

let address = Address::default()
    .with_country_code("BE")
    .with_organization("Example Logistics NV")
    .with_given_name("Jane")
    .with_family_name("Van Placeholder")
    .with_address_line1("Voorbeeldstraat 42")
    .with_postal_code("1000")
    .with_locality("Brussel");

let mut opts = DefaultFormatOptions::default();
opts.html = false;
opts.locale = "nl".into();
let formatted = DefaultFormatter::new().format(&address, &opts)?;
assert!(formatted.ends_with("1000 Brussel\nBelgië"));
```

## `PostalLabelFormatter`

`PostalLabelFormatter` follows Universal Postal Union (UPU) rules and defaults to plain text
(`html = false`). You must set `origin_country`; leaving it empty returns
`core::Error::EmptyOrigin`.

- Fields listed in `uppercase_fields` (such as `locality` for Belgium or the United Kingdom) are
  uppercased for mail sorting.
- **Domestic mail** (`address.country_code == origin_country`): the country name is omitted.
- **International mail** (`address.country_code != origin_country`): any country `postal_code_prefix`
  (such as `FI-` for Finland) is prepended to the postal code, and the destination country name is
  appended in uppercase in both the chosen locale and English (e.g. `BELGIQUE - BELGIUM`), or once
  when both strings match.

```rust
use laravel_rust_addressing::core::{Address, PostalLabelFormatOptions, PostalLabelFormatter};

let address = Address::default()
    .with_country_code("BE")
    .with_address_line1("Rue de l'Exemple 17")
    .with_postal_code("4000")
    .with_locality("Liège");

let mut opts = PostalLabelFormatOptions::default();
opts.origin_country = "FR".into();
opts.display.locale = "fr".into();
let label = PostalLabelFormatter::new().format(&address, &opts)?;
assert_eq!(label, "Rue de l'Exemple 17\n4000 LIÈGE\nBELGIQUE - BELGIUM");
```

## Zones and `PostalCodeHelper`

`Zone` groups one or more `ZoneTerritory` rules for shipping rates, tax regions or service areas.
Each territory matches an exact `country_code`, optional `administrative_area`, `locality`,
`dependent_locality`, and `included_postal_codes` / `excluded_postal_codes` rules.

Postal-code rules accept:

- Comma-separated exact values and numeric ranges (`"6691, 6991:6993"` or `"1000:1299"`), evaluated
  by numeric bounds without allocating an expanded list.
- Slash-delimited regular expressions (`"/(35|38)[0-9]{3}/"` or `"/ZE[0-9]/i"`), supporting PCRE
  flags `i`, `m`, `s`, `x` and `u`. Lookarounds, backreferences, and PCRE's `$`-before-trailing-newline
  match are not supported, and invalid or unsupported regex rules evaluate as non-matches (including
  in exclusion rules).

```rust
use laravel_rust_addressing::core::{Address, Zone, ZoneTerritory};

let german_vat = Zone::new(
    "german_vat",
    "German VAT",
    vec![
        ZoneTerritory::new("DE")?,
        ZoneTerritory::new("AT")?.with_included_postal_codes("6691, 6991:6993"),
    ],
)?;

let kleinswalsertal = Address::default()
    .with_country_code("AT")
    .with_postal_code("6992");
let vienna = Address::default()
    .with_country_code("AT")
    .with_postal_code("1010");

assert!(german_vat.matches(&kleinswalsertal));
assert!(!german_vat.matches(&vienna));
```

Constructing a `Zone` with an empty `id`, empty `label`, or empty `territories` returns
`core::Error::MissingProperty`. Constructing a `ZoneTerritory` with an empty `country_code` also
returns `core::Error::MissingProperty`.
