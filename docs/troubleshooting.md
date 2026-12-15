# Troubleshooting

Diagnose common lookup errors, formatting failures, validation surprises and Belgian postcode questions.

## `core::Error::EmptyOrigin` from `PostalLabelFormatter`

**Symptom:** `PostalLabelFormatter::format` returns `Err(Error::EmptyOrigin)`.

**Cause:** `PostalLabelFormatOptions::default()` initializes `origin_country` to an empty string,
matching PHP's `PostalLabelFormatter` requirement that callers explicitly identify domestic vs.
international mail.

**Fix:** Set `options.origin_country` to a 2-letter uppercase country code (for example `"BE"` or
`"US"`) before calling `format`.

## `AdapterError::CountryNotFound` or `404` on `/administrative-areas`

**Symptom:** `country_or_fail` returns `Err(AdapterError::CountryNotFound { code })` or
`GET /{prefix}/countries/{code}/administrative-areas` responds with HTTP `404`.

**Cause:** The code is not one of the 256 2-letter CLDR territory codes (for example `"UK"` instead
of `"GB"`, or a 3-letter code like `"BEL"` instead of `"BE"`).

**Fix:** Pass a 2-letter ISO/CLDR code (`"GB"`, `"BE"`, `"US"`). Case does not matter for
`Addressing::country` or the HTTP route, while `core::validate_country` matches PHP's
`CountryConstraint` and expects uppercase codes.

## `core::Error::UnknownLocale`

**Symptom:** `CountryRepository::get`, `get_all`, or `get_list` returns
`Err(Error::UnknownLocale(locale))`.

**Cause:** Neither the requested locale nor the configured `fallback_locale` matches any of the 148
bundled CLDR locales.

**Fix:** Keep `"en"` as the `fallback_locale` on `CountryRepository::with_locales` or
`AddressingConfig::fallback_locale` (`APP_FALLBACK_LOCALE=en`).

## Belgian postcodes accept `0000` or `9999`

**Symptom:** `PostalCodeRule` and `validate_address` accept `"0000"` or `"9999"` for Belgium (`BE`).

**Cause:** `commerceguys/addressing` v2.4.0 defines Belgium's postal-code pattern as `\d{4}` (any
four ASCII digits), and Belgium has no predefined subdivisions in Google's address metadata.

**Fix:** This matches PHP's `commerceguys/addressing` and `galahad/laravel-addressing`. When your
application needs exact Belgian postcode verification against Statbel's 1,149 active postcodes and
municipality/province/region lookups, use
[laravel-rust-belgian-postcodes](https://oss.bowerbird.si/belgian-postcodes/) alongside this crate.

## Administrative-area validation passes for Belgium or France

**Symptom:** `AdministrativeAreaRule` accepts any string when `country` is `"BE"` or `"FR"`.

**Cause:** Only 66 countries have predefined administrative areas in `commerceguys/addressing`. When
a country has no predefined areas, `galahad/laravel-addressing` passes the rule so international
forms do not block countries without state/province lists.

**Fix:** Check `country.administrative_areas().is_empty()` in your UI to hide or omit the
administrative-area input when a country does not use one.

## `Zone::matches` returns `false` for a lowercase country code

**Symptom:** A `ZoneTerritory::new("BE")` does not match an `Address` with `country_code("be")`.

**Cause:** Matching `commerceguys/addressing`, `ZoneTerritory::match` performs exact string
comparison on `country_code`, `administrative_area`, `locality` and `dependent_locality`.

**Fix:** Normalize `Address::with_country_code` to uppercase (`"BE"`) before matching zones.
