# laravel-rust-addressing

<!-- kit:badges -->
[![CI](https://img.shields.io/github/actions/workflow/status/bowerbird-si/laravel-rust-addressing/ci.yml?branch=main&style=flat&logo=githubactions&logoColor=white&label=CI)](https://github.com/bowerbird-si/laravel-rust-addressing/actions/workflows/ci.yml) [![status: pre-release](https://img.shields.io/badge/status-pre--release-orange?style=flat)](#status-and-licence) [![docs](https://img.shields.io/badge/docs-guide-blue?style=flat&logo=readthedocs)](https://github.com/bowerbird-si/laravel-rust-addressing/blob/main/docs/index.md) [![PHP parity: full](https://img.shields.io/badge/parity-full%20%C2%B7%20256%20fixtures-brightgreen?style=flat&logo=php)](#php-parity) [![MSRV 1.99](https://img.shields.io/badge/MSRV-1.99-blue?style=flat&logo=rust)](#compatibility) [![Licence: MIT AND CC-BY-4.0 AND Unicode-3.0](https://img.shields.io/badge/licence-MIT%20AND%20CC--BY--4.0%20AND%20Unicode--3.0-blue?style=flat)](#status-and-licence) [![unsafe forbidden](https://img.shields.io/badge/unsafe-forbidden-brightgreen?style=flat&logo=rust)](https://github.com/bowerbird-si/laravel-rust-addressing/blob/main/crates/laravel-rust-addressing/src/lib.rs)
<!-- /kit:badges -->

Rust port of [`galahad/laravel-addressing`](https://github.com/glhd/laravel-addressing) and [`commerceguys/addressing`](https://github.com/commerceguys/addressing): international address formats, countries, subdivisions, postal-code validation, zones and formatters.

Look up 256 countries across 148 Unicode CLDR v48 locales, inspect 206 country address formats and
549 hierarchical subdivision groups, validate addresses and postal codes, match shipping or tax zones,
and format display addresses or Universal Postal Union shipping labels. Use `laravel-rust-addressing`
with Laravel for Rust 0.3 or depend on `laravel-rust-addressing-core` directly without a framework.

## Quick start

```toml
[dependencies]
laravel-rust-addressing = { git = "https://github.com/bowerbird-si/laravel-rust-addressing" }
```

```rust
use laravel_rust_addressing::core::{Address, DefaultFormatOptions, PostalLabelFormatOptions};
use laravel_rust_addressing::{Addressing, PostalCodeRule};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let addressing = Addressing::new();
    let belgium = addressing.country_or_fail("be")?;
    println!("{} ({})", belgium.name(), belgium.country_code());

    let address = Address::default()
        .with_country_code(belgium.country_code())
        .with_given_name("Jane")
        .with_family_name("Van Placeholder")
        .with_address_line1("99 Example Street")
        .with_postal_code("1000")
        .with_locality("Brussels");

    let mut display = DefaultFormatOptions::default();
    display.html = false;
    println!(
        "Display address\n{}",
        addressing.default_formatter().format(&address, &display)?
    );

    let mut label = PostalLabelFormatOptions::default();
    label.origin_country = "US".into();
    println!(
        "\nPostal label\n{}",
        addressing.postal_label_formatter().format(&address, &label)?
    );

    let california = addressing
        .country_or_fail("US")?
        .administrative_area_or_fail("CA")?;
    println!("\n{} ({})", california.name(), california.code());
    println!(
        "Belgian postal code {} is valid: {}",
        address.postal_code(),
        PostalCodeRule::new().passes(
            &addressing,
            address.postal_code(),
            Some(belgium.country_code()),
            None
        ),
    );
    Ok(())
}
```

The same program is [`crates/laravel-rust-addressing/examples/quickstart.rs`](https://github.com/bowerbird-si/laravel-rust-addressing/blob/main/crates/laravel-rust-addressing/examples/quickstart.rs);
CI builds and runs it.

In a Laravel for Rust application, register `AddressingServiceProvider` to bind `Addressing`,
mount the JSON routes, and use the seven validation rules on `#[laravel::input]` structs:

```rust
use laravel::Application;
use laravel_rust_addressing::{
    AddressingServiceProvider, AdministrativeAreaRule, CountryRule, PostalCodeRule,
};

#[laravel::input]
#[validate(anyone)]
struct ShippingAddressInput {
    #[validate(required, CountryRule::new())]
    country: String,
    #[validate(AdministrativeAreaRule::new())]
    state: String,
    #[validate(required, PostalCodeRule::new())]
    postal_code: String,
}

fn configure() -> laravel::foundation::ApplicationBuilder {
    Application::configure().with_providers(|providers| {
        providers.add(AddressingServiceProvider);
    })
}
```

See the [guide](https://github.com/bowerbird-si/laravel-rust-addressing/blob/main/docs/index.md)
for formatting, zones, validation rules, HTTP routes, recipes and PHP migration notes.

## PHP parity

<!-- kit:parity -->
Follows [galahad/laravel-addressing](https://github.com/glhd/laravel-addressing) 4.0.0 (commit `38292f29022b`).

| Parity level | Abilities | Covered | Diverged | Planned | PHP fixtures | Last verified |
| --- | --- | --- | --- | --- | --- | --- |
| full | 44 | 36 | 8 | 0 | 256 | 2026-12-15 |

Fixtures are generated by PHP itself: PHP 8.5, commerceguys/addressing 2.4.0, galahad/laravel-addressing 4.0.0.

Every ability is listed in [`parity.toml`](https://github.com/bowerbird-si/laravel-rust-addressing/blob/main/parity.toml), with the tests that cover it or the reason it differs.
<!-- /kit:parity -->

## Differences from PHP

- **Dataset version (`commerceguys/addressing` v2.4.0).** Upstream `galahad/laravel-addressing` 4.0.0
  requires `commerceguys/addressing` `^1.4`, whereas this port bundles the newer
  `commerceguys/addressing` v2.4.0 dataset (CLDR v48, 256 countries across 148 locales, 206 address
  formats, 549 subdivision files, and `SubdivisionUpdater`).
- **Postal-code rule matching.** Following `commerceguys/addressing` v2.4.0's
  `AddressFormatConstraintValidator`, `PostalCodeRule` matches the full postal code case-insensitively
  against the subdivision's `postal_code_pattern` when defined or the country's `postal_code_pattern`
  otherwise (v1.4's `PatternType::START` and unanchored regexes are not used).
- **Per-call locale overrides.** `Addressing::country_in_locale` and `Addressing::countries(Some(locale))`
  always honour the requested locale instead of reusing a single cached locale map.
- **`SubdivisionEntity::is()`.** Compares subdivision code, country, and parent chain accurately; PHP's
  `Subdivision::is()` has an operator-precedence bug (`! $this->getCode() === $subdivision->getCode()`).
- **Application locale configuration.** Laravel for Rust 0.3 does not define `app.locale` or
  `app.fallback_locale` on its built-in app config section, so `AddressingConfig` reads `APP_LOCALE`
  and `APP_FALLBACK_LOCALE` directly.
- **Route names and empty JSON options.** Laravel for Rust 0.3 mounts the JSON handlers without PHP's
  named route identifiers (`galahad.addressing.*`), and returns `"options": {}` (JSON object) rather
  than PHP's `json_encode([])` (`"options": []`) when a country has no administrative areas (such as
  Belgium).
- **Immutable collections and no macros.** `CountryCollection` and `SubdivisionCollection` expose
  typed Rust iterators and `to_select_array()` without PHP's mutable `ArrayAccess` collection methods
  or `Macroable` extensions.
- **Embedded data without custom filesystem paths.** Repositories embed the pinned v2.4.0 datasets as
  gzip-compressed JSON and decode them lazily on first use, without PHP's custom `$definitionPath`
  arguments, repository interfaces, or raw array value-object constructors.
- **Regex engine in `PostalCodeHelper`.** Rules starting with `/` translate PCRE modifiers (`i`, `m`,
  `s`, `x`, `u`) to Rust's linear-time `regex` engine; lookarounds, backreferences, and PCRE's
  default `$`-before-trailing-newline match are not supported, and invalid or unsupported regex rules
  evaluate as non-matches (including in exclusion rules). Numeric postal-code ranges (`1000:1299`)
  compare bounds directly without expanding ranges into memory.

[Migrating from PHP](https://github.com/bowerbird-si/laravel-rust-addressing/blob/main/docs/migrating-from-php.md)
maps the ported PHP classes, rules, routes and exceptions to Rust.

## Installation and configuration

```toml
[dependencies]
laravel-rust-addressing = { git = "https://github.com/bowerbird-si/laravel-rust-addressing" }
```

For programs without Laravel for Rust, depend on `laravel-rust-addressing-core`:

```toml
[dependencies]
laravel-rust-addressing-core = { git = "https://github.com/bowerbird-si/laravel-rust-addressing" }
```

Register `AddressingServiceProvider` in your application. Configure routes and locales via
environment variables or `AddressingConfig`:

| Setting | Environment variable | Default |
| --- | --- | --- |
| `routes_enabled` | `ADDRESSING_ROUTES_ENABLED` | `true` |
| `routes_prefix` | `ADDRESSING_ROUTES_PREFIX` | `"galahad/addressing"` |
| `locale` | `APP_LOCALE` | `"en"` |
| `fallback_locale` | `APP_FALLBACK_LOCALE` | `"en"` |

See [Getting started](https://github.com/bowerbird-si/laravel-rust-addressing/blob/main/docs/getting-started.md)
and [Validation and routes](https://github.com/bowerbird-si/laravel-rust-addressing/blob/main/docs/validation-and-routes.md).

## Compatibility

<!-- kit:compatibility -->
| Crate | Framework | Lowest supported | Latest tested | MSRV |
| --- | --- | --- | --- | --- |
| `laravel-rust-addressing` | `laravel-rust` 0.3 | 0.3.0 | 0.3.0 | 1.99 |
| `laravel-rust-addressing-core` | none | — | — | 1.99 |
<!-- /kit:compatibility -->

<!-- kit:counts -->
31 tests · 256 PHP fixtures (counted by `kit readme`)
<!-- /kit:counts -->

<!-- kit:related -->
## Related packages

- [`laravel-go-addressing`](https://github.com/bowerbird-si/laravel-go-addressing): the Go version of this package.
- [`laravel-rust-belgian-postcodes`](https://github.com/bowerbird-si/laravel-rust-belgian-postcodes): exact Statbel Belgian postcodes, municipalities, provinces and regions.
<!-- /kit:related -->

## Contributing

Issues and pull requests are welcome, of any size: bug reports, failing test cases, docs fixes, new
features. Contributions written with AI coding agents are welcome too; please say what you checked. Run
`scripts/kit ci` before opening a pull request, and see [CONTRIBUTING.md](CONTRIBUTING.md). If you aren't
sure, open an issue first.

## Credits

Ports [`galahad/laravel-addressing`](https://github.com/glhd/laravel-addressing) 4.0.0 and
[`commerceguys/addressing`](https://github.com/commerceguys/addressing) v2.4.0.

### Provenance

The embedded data tables in `crates/laravel-rust-addressing-core/data/` are generated reproducibly by
[`scripts/generate-data.php`](https://github.com/bowerbird-si/laravel-rust-addressing/blob/main/scripts/generate-data.php)
from `commerceguys/addressing` v2.4.0 (commit `164051e14fde8e2805096035c83964f36af22e62`, MIT):

- **Country names and metadata** (`countries.json.gz`): derived from Unicode CLDR v48
  (`unicode-org/cldr-json`), licensed under `Unicode-3.0` (`LICENSES/Unicode-3.0.txt`).
- **Address formats and subdivisions** (`address_formats.json.gz`, `subdivisions.json.gz`): initially
  generated from Google's [Address Data Service](https://chromium-i18n.appspot.com/ssl-address)
  (Copyright 2021 Google LLC, licensed under `CC-BY-4.0`, `LICENSES/CC-BY-4.0.txt`) and maintained by
  `commerceguys/addressing` under MIT.
- **Subdivision update map** (`subdivision_updates.json.gz`): from `commerceguys/addressing` v2.4.0
  (MIT).
- **Per-country timezone identifiers** (in `countries.json.gz`): IANA Time Zone Database (Public
  Domain, via PHP 8.5's bundled tzdb).

All upstream copyright notices and licence texts are preserved in [NOTICE](NOTICE) and
[LICENSES/](LICENSES/).

## Status and licence

<!-- kit:licence -->
Licence: `MIT AND CC-BY-4.0 AND Unicode-3.0`. The [MIT licence](LICENSE) covers the code.

- `laravel-rust-addressing`: `MIT AND CC-BY-4.0 AND Unicode-3.0`. See [NOTICE](https://github.com/bowerbird-si/laravel-rust-addressing/blob/main/crates/laravel-rust-addressing/NOTICE) and [LICENSES/](https://github.com/bowerbird-si/laravel-rust-addressing/tree/main/crates/laravel-rust-addressing/LICENSES/) for bundled data.
- `laravel-rust-addressing-core`: `MIT AND CC-BY-4.0 AND Unicode-3.0`. See [NOTICE](https://github.com/bowerbird-si/laravel-rust-addressing/blob/main/crates/laravel-rust-addressing-core/NOTICE) and [LICENSES/](https://github.com/bowerbird-si/laravel-rust-addressing/tree/main/crates/laravel-rust-addressing-core/LICENSES/) for bundled data.
<!-- /kit:licence -->

Active maintenance. Dataset attribution is in [NOTICE](NOTICE).

Community package, not affiliated with Laravel.
