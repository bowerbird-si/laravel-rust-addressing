# Changelog

All notable changes to this package. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow the package standards'
versioning rules: while the version is `0.x`, a minor release may break, a patch never does.

## [Unreleased]

## [0.5.0] - 2026-12-30

### Changed

- **Breaking:** Addressing now follows Laravel's current language and configured fallback.

### Migration from 0.4

Before, `APP_LOCALE=en` kept country names in English even when a request switched to French.
After upgrading, that request gets French names. Set `ADDRESSING_LOCALE=en` to keep English
and `ADDRESSING_FALLBACK_LOCALE=en` to pin the fallback. Explicit lookup languages still win.

## [0.4.0] - 2026-12-27

Requires `laravel-rust` 0.7 (was 0.5).

### Changed

- **Breaking:** requires `laravel-rust` 0.7 (was 0.5).

### Migration from 0.3
Update both dependencies if you use the Laravel adapter.
Before:

```toml
[dependencies]
laravel-rust = "0.5"
laravel-rust-addressing = "0.3"
```

After:

```toml
[dependencies]
laravel-rust = "0.7"
laravel-rust-addressing = "0.4"
```

If you use only `laravel-rust-addressing-core`, update it to `"0.4"`. The core crate remains independent of Laravel.

## [0.3.0] - 2026-12-23

Requires `laravel-rust` 0.5 (was 0.4).

### Changed

- **Breaking:** requires `laravel-rust` 0.5 (was 0.4).

### Added

- A Discord community badge, a "Questions and help" contact in the issue chooser and `SUPPORT.md`.

### Fixed

- The install commands and requirement lines in the README and the guides name the current versions.

### Migration from 0.2

Update both dependencies if you use the Laravel adapter.

Before:

```toml
[dependencies]
laravel-rust = "0.4"
laravel-rust-addressing = "0.2"
```

After:

```toml
[dependencies]
laravel-rust = "0.5"
laravel-rust-addressing = "0.3"
```

If you use only `laravel-rust-addressing-core`, update it to `"0.3"`. The core crate remains independent of Laravel.

## [0.2.0] - 2026-12-17

Requires `laravel-rust` 0.4 (was 0.3).

### Changed

- **Breaking:** requires `laravel-rust` 0.4 (was 0.3).
- Framework 0.4 compatibility: fix: migrate InputValue pattern matches to accessor methods.

### Migration from 0.1

Update both dependencies if you use the Laravel adapter.

Before:

```toml
[dependencies]
laravel-rust = "0.3"
laravel-rust-addressing = "0.1"
```

After:

```toml
[dependencies]
laravel-rust = "0.4"
laravel-rust-addressing = "0.2"
```

If you use only `laravel-rust-addressing-core`, update it to `"0.2"`. The core crate remains independent of Laravel.

## [0.1.0] - 2026-12-15

Requires `laravel-rust` 0.3 (adapter crate); `laravel-rust-addressing-core` has no framework dependency.

### Added

- Framework-free `laravel-rust-addressing-core` crate porting `commerceguys/addressing` v2.4.0:
  256 countries across 148 Unicode CLDR v48 locales, 206 country address formats (including Belgium),
  549 hierarchical subdivision groups, `SubdivisionUpdater`, `Locale` resolution, `DefaultFormatter`
  (HTML and plain text), `PostalLabelFormatter` (UPU domestic and international labels), `Zone` /
  `ZoneTerritory` / `PostalCodeHelper`, and `validate_country` / `validate_address` /
  `validate_postal_code`.
- Laravel for Rust 0.3 adapter crate `laravel-rust-addressing` porting `galahad/laravel-addressing`
  4.0.0: `AddressingServiceProvider`, `AddressingConfig`, injectable `Addressing` service and async
  helpers, `CountryEntity` / `SubdivisionEntity` / `AdministrativeArea` collections, all 7 validation
  rules (`CountryRule`, `CountryCodeRule`, `CountryNameRule`, `AdministrativeAreaRule`,
  `AdministrativeAreaCodeRule`, `AdministrativeAreaNameRule`, `PostalCodeRule`), `en` and `pt-br`
  validation messages, and both JSON routes (`/{prefix}/countries` and
  `/{prefix}/countries/{country_code}/administrative-areas`).
- Reproducible data generator (`scripts/generate-data.php`), embedded gzip-compressed datasets with
  full `MIT AND CC-BY-4.0 AND Unicode-3.0` licensing (`NOTICE`, `LICENSES/`), and 256 PHP 8.5
  conformance fixtures.
- User documentation in `docs/`, landing page metadata (`docs/home.toml`), compiled snippet tests,
  and runnable `examples/quickstart.rs`.
