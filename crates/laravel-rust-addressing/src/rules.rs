//! Validation rules from galahad/laravel-addressing 4.0.0 (MIT).

use laravel::validation::{Field, InputValue, Rule, RuleError, ValidationRule};

use crate::core::{AddressField, PostalCodeType, validate_postal_code};
use crate::translations::validation_message;
use crate::{Addressing, CountryEntity};

fn text(value: Option<&InputValue>) -> Option<&str> {
    match value? {
        InputValue::String(value) => Some(value),
        _ => None,
    }
}

fn verdict(
    field: &Field<'_>,
    addressing: &Addressing,
    key: &str,
    label: &str,
    passes: bool,
) -> Result<(), RuleError> {
    if passes {
        Ok(())
    } else {
        Err(field.reject(validation_message(addressing.locale(), key, ":attribute", label)))
    }
}

macro_rules! into_rule {
    ($rule:ident) => {
        impl From<$rule> for Rule {
            fn from(rule: $rule) -> Self {
                Self::custom(rule)
            }
        }
    };
}

macro_rules! country_rule {
    ($rule:ident, $php:literal, $key:literal, $lookup:ident, $example:literal) => {
        #[doc = concat!("The `", $key, "` rule from `Galahad\\LaravelAddressing\\Support\\Validation\\Rules\\", $php, "`.")]
        #[derive(Clone, Copy, Debug, Default)]
        pub struct $rule;

        impl $rule {
            #[doc = concat!("Creates `Galahad\\LaravelAddressing\\Support\\Validation\\Rules\\", $php, "`.")]
            pub const fn new() -> Self {
                Self
            }

            #[doc = concat!("Tests a value such as `", $example, "` as in `Galahad\\LaravelAddressing\\Support\\Validation\\Rules\\", $php, "::passes`.")]
            pub fn passes(&self, addressing: &Addressing, value: &str) -> bool {
                addressing.$lookup(value).is_some()
            }
        }

        impl ValidationRule for $rule {
            async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
                let addressing = laravel::resolve::<Addressing>().await?;
                let passes = text(field.value).is_some_and(|value| self.passes(&addressing, value));
                verdict(field, &addressing, $key, "", passes)
            }
        }

        into_rule!($rule);
    };
}

country_rule!(CountryRule, "LooseCountryRule", "country", find_country, "BE");
country_rule!(CountryCodeRule, "CountryCodeRule", "country_code", country, "BE");
country_rule!(
    CountryNameRule,
    "CountryNameRule",
    "country_name",
    country_by_name,
    "Belgium"
);

#[derive(Clone, Debug)]
struct CountrySource {
    field: String,
    fixed: Option<String>,
}

impl Default for CountrySource {
    fn default() -> Self {
        Self {
            field: "country".into(),
            fixed: None,
        }
    }
}

impl CountrySource {
    fn resolve(&self, addressing: &Addressing, input: Option<&str>) -> Option<CountryEntity> {
        if let Some(code) = &self.fixed {
            return addressing.country(code);
        }
        addressing.find_country(input?)
    }
}

macro_rules! area_rule {
    ($rule:ident, $php:literal, $key:literal, $lookup:expr, $example:literal) => {
        #[doc = concat!("The `", $key, "` rule from `Galahad\\LaravelAddressing\\Support\\Validation\\Rules\\", $php, "`.")]
        #[derive(Clone, Debug, Default)]
        pub struct $rule {
            country: CountrySource,
        }

        impl $rule {
            #[doc = concat!("Creates `Galahad\\LaravelAddressing\\Support\\Validation\\Rules\\", $php, "` with the `country` field.")]
            pub fn new() -> Self {
                Self::default()
            }

            /// Sets the country field read by `Galahad\LaravelAddressing\Support\Validation\Validator`, such as `country_code`.
            #[must_use]
            pub fn country_field(mut self, field: impl Into<String>) -> Self {
                self.country.field = field.into();
                self
            }

            #[doc = concat!("Supplies a fixed country such as `US` to `Galahad\\LaravelAddressing\\Support\\Validation\\Rules\\", $php, "`.")]
            #[must_use]
            pub fn country(mut self, code: impl Into<String>) -> Self {
                self.country.fixed = Some(code.into());
                self
            }

            #[doc = concat!("Tests a value such as `", $example, "` as in `Galahad\\LaravelAddressing\\Support\\Validation\\Rules\\", $php, "::passes`.")]
            pub fn passes(&self, addressing: &Addressing, value: &str, country: Option<&str>) -> bool {
                self.country.resolve(addressing, country)
                    .is_some_and(|country| Self::passes_in_country(value, &country))
            }

            fn passes_in_country(value: &str, country: &CountryEntity) -> bool {
                if value.is_empty() && !country.address_format().required_fields().contains(&AddressField::AdministrativeArea) {
                    return true;
                }
                country.try_administrative_areas()
                    .is_ok_and(|areas| areas.is_empty() || ($lookup)(&areas, value))
            }
        }

        impl ValidationRule for $rule {
            async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
                let addressing = laravel::resolve::<Addressing>().await?;
                let country = self.country.resolve(&addressing, text(field.get(&self.country.field)));
                let label = country.as_ref()
                    .and_then(CountryEntity::administrative_area_label)
                    .unwrap_or("administrative area");
                let passes = text(field.value).zip(country.as_ref())
                    .is_some_and(|(value, country)| Self::passes_in_country(value, country));
                verdict(field, &addressing, $key, label, passes)
            }
        }

        into_rule!($rule);
    };
}

use crate::SubdivisionCollection;

area_rule!(
    AdministrativeAreaRule,
    "LooseAdministrativeAreaRule",
    "administrative_area",
    |areas: &SubdivisionCollection, value| areas.by_code(value).or_else(|| areas.by_name(value)).is_some(),
    "PA"
);
area_rule!(
    AdministrativeAreaCodeRule,
    "AdministrativeAreaCodeRule",
    "administrative_area_code",
    |areas: &SubdivisionCollection, value| areas.by_code(value).is_some(),
    "PA"
);
area_rule!(
    AdministrativeAreaNameRule,
    "AdministrativeAreaNameRule",
    "administrative_area_name",
    |areas: &SubdivisionCollection, value| areas.by_name(value).is_some(),
    "Pennsylvania"
);

/// The `postal_code` rule from `Galahad\LaravelAddressing\Support\Validation\Rules\PostalCodeRule`.
///
/// ```
/// use laravel_rust_addressing::{Addressing, PostalCodeRule};
/// assert!(PostalCodeRule::new().passes(&Addressing::new(), "1000", Some("BE"), None));
/// ```
#[derive(Clone, Debug, Default)]
pub struct PostalCodeRule {
    country: CountrySource,
    administrative_area_field: Option<String>,
}

impl PostalCodeRule {
    /// Creates `Galahad\LaravelAddressing\Support\Validation\Rules\PostalCodeRule` with the default form field names.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the country field as in `Galahad\LaravelAddressing\Support\Validation\Validator`.
    #[must_use]
    pub fn country_field(mut self, field: impl Into<String>) -> Self {
        self.country.field = field.into();
        self
    }

    /// Supplies a fixed country to `Galahad\LaravelAddressing\Support\Validation\Rules\PostalCodeRule`, such as `BE`.
    #[must_use]
    pub fn country(mut self, code: impl Into<String>) -> Self {
        self.country.fixed = Some(code.into());
        self
    }

    /// Sets the area field read by `Galahad\LaravelAddressing\Support\Validation\Validator`.
    ///
    /// The default checks `administrative_area`, `state`, then `province`.
    #[must_use]
    pub fn administrative_area_field(mut self, field: impl Into<String>) -> Self {
        self.administrative_area_field = Some(field.into());
        self
    }

    /// Tests a value as in `Galahad\LaravelAddressing\Support\Validation\Rules\PostalCodeRule::passes`.
    ///
    /// The country and area arguments accept each entity's code or name.
    pub fn passes(
        &self,
        addressing: &Addressing,
        value: &str,
        country: Option<&str>,
        administrative_area: Option<&str>,
    ) -> bool {
        self.country
            .resolve(addressing, country)
            .is_some_and(|country| Self::passes_in_country(value, &country, administrative_area))
    }

    fn passes_in_country(value: &str, country: &CountryEntity, administrative_area: Option<&str>) -> bool {
        let area = administrative_area.and_then(|area| country.find_administrative_area(area));
        validate_postal_code(country.country_code(), area.as_ref().map(|area| area.id()), value)
            .is_ok_and(|valid| valid)
    }

    fn area_input<'a>(&self, field: &Field<'a>) -> Option<&'a InputValue> {
        const DEFAULT_FIELDS: &[&str] = &["administrative_area", "state", "province"];
        let custom = self.administrative_area_field.as_deref();
        let names = custom.as_ref().map_or(DEFAULT_FIELDS, std::slice::from_ref);
        names.iter().filter_map(|name| field.get(name)).find(|value| {
            !matches!(value, InputValue::Null)
                && !matches!(value, InputValue::String(text) if text.is_empty() || text == "0")
        })
    }
}

impl ValidationRule for PostalCodeRule {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        let addressing = laravel::resolve::<Addressing>().await?;
        let country = self
            .country
            .resolve(&addressing, text(field.get(&self.country.field)));
        let label = match country
            .as_ref()
            .and_then(|country| country.address_format().postal_code_type())
        {
            Some(PostalCodeType::Zip) => "zip",
            Some(PostalCodeType::Eircode) => "eircode",
            Some(PostalCodeType::Pin) => "pin",
            _ => "postal code",
        };
        let area = self.area_input(field);
        let passes = (area.is_none() || text(area).is_some())
            && text(field.value)
                .zip(country.as_ref())
                .is_some_and(|(value, country)| Self::passes_in_country(value, country, text(area)));
        verdict(field, &addressing, "postal_code", label, passes)
    }
}

into_rule!(PostalCodeRule);
