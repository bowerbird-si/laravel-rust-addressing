use crate::{Error, Locale, data, php_empty};
use serde::Deserialize;
use std::{collections::BTreeMap, sync::OnceLock};

type CountryList = Vec<(String, String)>;
type ResolvedList = (String, &'static [(String, String)]);

#[derive(Debug, Deserialize)]
struct CountryData {
    base: BTreeMap<String, BaseCountry>,
    locales: BTreeMap<String, CountryList>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
struct BaseCountry {
    alpha3: Option<String>,
    numeric: Option<String>,
    currency: Option<String>,
    timezones: Vec<String>,
}

fn definitions() -> Result<&'static CountryData, Error> {
    static DATA: OnceLock<Result<CountryData, Error>> = OnceLock::new();
    data(&DATA, "countries", include_bytes!("../data/countries.json.gz"))
}

/// Localized country from `CommerceGuys\Addressing\Country\Country`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Country {
    country_code: String,
    name: String,
    locale: String,
    base: &'static BaseCountry,
}

impl Country {
    /// Returns the code from `CommerceGuys\Addressing\Country\Country::getCountryCode`.
    pub fn country_code(&self) -> &str {
        &self.country_code
    }

    /// Returns the name from `CommerceGuys\Addressing\Country\Country::getName`.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Returns the code from `CommerceGuys\Addressing\Country\Country::getThreeLetterCode`.
    pub fn three_letter_code(&self) -> Option<&str> {
        self.base.alpha3.as_deref()
    }

    /// Returns the code from `CommerceGuys\Addressing\Country\Country::getNumericCode`.
    pub fn numeric_code(&self) -> Option<&str> {
        self.base.numeric.as_deref()
    }

    /// Returns the code from `CommerceGuys\Addressing\Country\Country::getCurrencyCode`.
    pub fn currency_code(&self) -> Option<&str> {
        self.base.currency.as_deref()
    }

    /// Returns the name's locale from `CommerceGuys\Addressing\Country\Country::getLocale`.
    pub fn locale(&self) -> &str {
        &self.locale
    }

    /// Returns the time zones from `CommerceGuys\Addressing\Country\Country::getTimezones`.
    pub fn timezones(&self) -> &[String] {
        &self.base.timezones
    }
}

/// Localized country lookup from `CommerceGuys\Addressing\Country\CountryRepository`.
///
/// ```
/// use laravel_rust_addressing_core::CountryRepository;
/// assert_eq!(CountryRepository::new().get("BE", Some("nl"))?.name(), "België");
/// # Ok::<(), laravel_rust_addressing_core::Error>(())
/// ```
#[derive(Clone, Debug)]
pub struct CountryRepository {
    default_locale: String,
    fallback_locale: String,
}

impl Default for CountryRepository {
    fn default() -> Self {
        Self::new()
    }
}

impl CountryRepository {
    /// Creates an English repository as in `CommerceGuys\Addressing\Country\CountryRepository::__construct`.
    pub fn new() -> Self {
        Self::with_locales("en", "en")
    }

    /// Sets the default and fallback locales of `CommerceGuys\Addressing\Country\CountryRepository::__construct`.
    pub fn with_locales(default: impl Into<String>, fallback: impl Into<String>) -> Self {
        Self {
            default_locale: default.into(),
            fallback_locale: fallback.into(),
        }
    }

    /// Finds a country as in `CommerceGuys\Addressing\Country\CountryRepository::get`.
    pub fn get(&self, code: &str, locale: Option<&str>) -> Result<Country, Error> {
        let code = code.to_ascii_uppercase();
        let data = definitions()?;
        let base = data
            .base
            .get(&code)
            .ok_or_else(|| Error::UnknownCountry(code.clone()))?;
        let (locale, list) = self.resolve_list(locale)?;
        let name = list
            .iter()
            .find(|(key, _)| key == &code)
            .map(|(_, name)| name)
            .ok_or_else(|| Error::Data("countries", format!("missing {code} from {locale}")))?;
        Ok(Country {
            country_code: code,
            name: name.clone(),
            locale,
            base,
        })
    }

    /// Gets countries in locale collation order as in `CommerceGuys\Addressing\Country\CountryRepository::getAll`.
    pub fn get_all(&self, locale: Option<&str>) -> Result<Vec<Country>, Error> {
        let data = definitions()?;
        let (locale, list) = self.resolve_list(locale)?;
        list.iter()
            .map(|(code, name)| {
                let base = data
                    .base
                    .get(code)
                    .ok_or_else(|| Error::Data("countries", format!("missing base definition for {code}")))?;
                Ok(Country {
                    country_code: code.clone(),
                    name: name.clone(),
                    locale: locale.clone(),
                    base,
                })
            })
            .collect()
    }

    /// Gets codes and names in locale collation order as in `CommerceGuys\Addressing\Country\CountryRepository::getList`.
    pub fn get_list(&self, locale: Option<&str>) -> Result<CountryList, Error> {
        Ok(self.resolve_list(locale)?.1.to_vec())
    }

    /// Lists the locale tags supported by `CommerceGuys\Addressing\Country\CountryRepository`.
    pub fn available_locales(&self) -> Result<Vec<&'static str>, Error> {
        Ok(definitions()?.locales.keys().map(String::as_str).collect())
    }

    pub(crate) fn contains(&self, code: &str) -> Result<bool, Error> {
        Ok(definitions()?.base.contains_key(code))
    }

    pub(crate) fn resolve_list(&self, locale: Option<&str>) -> Result<ResolvedList, Error> {
        let data = definitions()?;
        let locale = locale
            .filter(|value| !php_empty(value))
            .unwrap_or(&self.default_locale);
        let locale = Locale::resolve_if(locale, Some(&self.fallback_locale), |key| {
            data.locales.contains_key(key)
        })?;
        let list = data
            .locales
            .get(&locale)
            .ok_or_else(|| Error::UnknownLocale(locale.clone()))?;
        Ok((locale, list))
    }
}
