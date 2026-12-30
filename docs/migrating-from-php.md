# Migrating from PHP

Map the ported classes, validation rules, routes, config keys and exceptions from `galahad/laravel-addressing` 4.0.0 and `commerceguys/addressing` v2.4.0 to Rust.

## Before and after

### Country and subdivision lookup

PHP (`galahad/laravel-addressing`):

```php
use Galahad\LaravelAddressing\Support\Facades\Addressing;

$usa = Addressing::countryOrFail('US');
$state = $usa->administrativeAreaOrFail('CA');
$options = $usa->administrativeAreas()->toSelectArray();
```

Rust (`laravel-rust-addressing`):

```rust
use laravel_rust_addressing::Addressing;

let addressing = Addressing::new();
let usa = addressing.country_or_fail("US")?;
let state = usa.administrative_area_or_fail("CA")?;
let options = usa.administrative_areas().to_select_array();
```

### Validation rules

PHP:

```php
$request->validate([
    'country' => ['required', 'country'],
    'state' => ['administrative_area:country'],
    'postal_code' => ['required', 'postal_code:country,state'],
]);
```

Rust:

```rust
use laravel_rust_addressing::{AdministrativeAreaRule, CountryRule, PostalCodeRule};

#[laravel::input]
#[validate(anyone)]
struct AddressForm {
    #[validate(required, CountryRule::new())]
    country: String,
    #[validate(AdministrativeAreaRule::new().country_field("country"))]
    state: String,
    #[validate(required, PostalCodeRule::new().country_field("country").administrative_area_field("state"))]
    postal_code: String,
}
```

## API mapping

### `galahad/laravel-addressing` 4.0.0

| PHP | Rust |
| --- | --- |
| `Addressing::country($code, $locale)` | `Addressing::country(code)` / `country_in_locale(code, locale)` / async `country(code)` |
| `Addressing::countryOrFail($code)` | `Addressing::country_or_fail(code)` / async `country_or_fail(code)` |
| `Addressing::countries($locale)` | `Addressing::countries(locale)` / async `countries(locale)` |
| `Addressing::countryByName($name)` | `Addressing::country_by_name(name)` / async `country_by_name(name)` |
| `Addressing::findCountry($input)` | `Addressing::find_country(input)` / async `find_country(input)` |
| `Country::addressFormat()` | `CountryEntity::address_format()` |
| `Country::getAdministrativeAreaLabel()` | `CountryEntity::administrative_area_label()` |
| `Country::getLocalityLabel()` | `CountryEntity::locality_label()` |
| `Country::administrativeAreas()` | `CountryEntity::administrative_areas()` |
| `Country::administrativeArea($code)` | `CountryEntity::administrative_area(code)` |
| `Country::administrativeAreaOrFail($code)` | `CountryEntity::administrative_area_or_fail(code)` |
| `Country::administrativeAreaByName($name)` | `CountryEntity::administrative_area_by_name(name)` |
| `Country::findAdministrativeArea($input)` | `CountryEntity::find_administrative_area(input)` |
| `Country::is($other)` | `CountryEntity::is(other)` |
| `Subdivision::is($other)` | `SubdivisionEntity::is(other)` |
| `CountryCollection::toSelectArray()` | `CountryCollection::to_select_array()` |
| `SubdivisionCollection::toSelectArray()` | `SubdivisionCollection::to_select_array()` |
| `country` / `country_code` / `country_name` | `CountryRule` / `CountryCodeRule` / `CountryNameRule` |
| `administrative_area` / `_code` / `_name` | `AdministrativeAreaRule` / `AdministrativeAreaCodeRule` / `AdministrativeAreaNameRule` |
| `postal_code:country,state` | `PostalCodeRule::new().country_field("country").administrative_area_field("state")` |
| `config('addressing.routes.enabled')` | `AddressingConfig::routes_enabled` (`ADDRESSING_ROUTES_ENABLED`) |
| `config('addressing.routes.prefix')` | `AddressingConfig::routes_prefix` (`ADDRESSING_ROUTES_PREFIX`) |
| `CountryNotFoundException` | `AdapterError::CountryNotFound` |
| `AdministrativeAreaNotFoundException` | `AdapterError::AdministrativeAreaNotFound` |

### `commerceguys/addressing` v2.4.0

| PHP | Rust (`laravel_rust_addressing_core`) |
| --- | --- |
| `Address` (`with*` mutators) | `Address` (`with_*` builder methods, default locale `"und"`) |
| `Locale::canonicalize()` / `replaceAlias()` / `getParent()` / `getCandidates()` / `match()` / `matchCandidates()` / `resolve()` | `Locale::canonicalize` / `replace_alias` / `parent` / `candidates` / `matches` / `match_candidates` / `resolve` |
| `CountryRepository::get()` / `getAll()` / `getList()` | `CountryRepository::get` / `get_all` / `get_list` |
| `AddressFormatRepository::get()` / `getAll()` | `AddressFormatRepository::get` / `get_all` |
| `AddressFormatHelper::getGroupedFields()` / `getRequiredFields()` | `AddressFormatHelper::grouped_fields` / `required_fields` |
| `FieldOverrides` / `FieldOverride` | `FieldOverrides` / `FieldOverride` |
| `SubdivisionRepository::get()` / `getAll()` / `getList()` | `SubdivisionRepository::get` / `get_all` / `get_list` |
| `SubdivisionUpdater::updateValue()` / `getUpdateMap()` | `SubdivisionUpdater::update_value` / `update_map` |
| `DefaultFormatter::format()` | `DefaultFormatter::format` with `DefaultFormatOptions` |
| `PostalLabelFormatter::format()` | `PostalLabelFormatter::format` with `PostalLabelFormatOptions` |
| `PostalCodeHelper::match()` | `PostalCodeHelper::matches` |
| `Zone` / `ZoneTerritory` | `Zone` / `ZoneTerritory` |
| `CountryConstraint` / `AddressFormatConstraint` | `validate_country` / `validate_address` with `AddressValidationOptions` |

## Deliberate differences

1. **v2.4.0 dataset on the Laravel adapter.** Upstream `galahad/laravel-addressing` 4.0.0 installs
   `commerceguys/addressing` `^1.4`, whereas this port bundles `commerceguys/addressing` v2.4.0
   (CLDR v48, ISO subdivision keys, `SubdivisionUpdater`, and full-match subdivision postal-code
   patterns). If you have legacy v1.x subdivision names stored in a database (such as `"Tokyo"` or
   `"Madrid"`), pass them through `SubdivisionUpdater::update_value`.
2. **Full-match `PostalCodeRule`.** `PostalCodeRule` uses v2.4.0's full-match case-insensitive
   pattern check instead of v1.4's `PatternType::START` and unanchored regexes.
3. **Per-call locale overrides.** Passing a locale to `Addressing::country_in_locale` or
   `Addressing::countries(Some("fr-BE"))` always loads that locale rather than returning a cached
   first-call locale.
4. **Fixed `SubdivisionEntity::is()`.** PHP's `Subdivision::is()` evaluates
   `! $this->getCode() === $subdivision->getCode()`, which has a precedence bug. Rust compares
   code, country, and parent chain properly.
5. **Locale config source.** Laravel supplies the request language and application fallback. Set `ADDRESSING_LOCALE` or `ADDRESSING_FALLBACK_LOCALE` to override either one. An explicit lookup language still wins.
6. **Route names and empty JSON options.** Laravel for Rust 0.3 mounts the JSON handlers without
   PHP's named route identifiers (`galahad.addressing.*`). When a country has no administrative
   areas (such as Belgium), Rust returns `"options": {}` (JSON object) rather than PHP's
   `json_encode([])` (`"options": []`).
7. **Immutable collections and no macros.** `CountryCollection` and `SubdivisionCollection` expose
   typed iterators and `to_select_array()` without PHP's mutable `ArrayAccess` collection methods
   or `Macroable` extensions.
8. **Embedded data without custom filesystem paths.** Repositories embed the pinned v2.4.0
   datasets directly without runtime `$definitionPath` overrides, repository interfaces, or raw
   array value-object constructors.
9. **Regex engine in `PostalCodeHelper`.** Uses Rust's linear-time `regex` crate (supporting `i`,
   `m`, `s`, `x` and `u` flags); lookarounds, backreferences, and PCRE's `$`-before-trailing-newline
   match are not supported, and invalid or unsupported regex rules evaluate as non-matches
   (including in exclusion rules).
