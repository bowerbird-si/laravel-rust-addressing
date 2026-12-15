use std::{ops::Deref, sync::Arc};

use indexmap::IndexMap;

use crate::AdapterError;
use crate::core::{self, AddressFormat, Country, Subdivision, SubdivisionRepository};

#[derive(Debug)]
struct CountryData {
    base: Country,
    format: AddressFormat,
}

/// Read-only wrapper for `Galahad\LaravelAddressing\Entity\Country`.
///
/// ```
/// use laravel_rust_addressing::Addressing;
/// let us = Addressing::new().country_or_fail("us")?;
/// assert_eq!(us.administrative_area_label(), Some("state"));
/// assert_eq!(us.administrative_area_or_fail("ca")?.name(), "California");
/// # Ok::<(), laravel_rust_addressing::AdapterError>(())
/// ```
#[derive(Clone, Debug)]
pub struct CountryEntity(Arc<CountryData>);

impl CountryEntity {
    pub(crate) fn new(base: Country, format: AddressFormat) -> Self {
        Self(Arc::new(CountryData { base, format }))
    }

    /// The ISO alpha-2 code of `Galahad\LaravelAddressing\Entity\Country::getCountryCode`, such as `BE`.
    pub fn country_code(&self) -> &str {
        self.0.base.country_code()
    }

    /// The localized name of `Galahad\LaravelAddressing\Entity\Country::getName`, such as `Belgium`.
    pub fn name(&self) -> &str {
        self.0.base.name()
    }

    /// The alpha-3 code of `Galahad\LaravelAddressing\Entity\Country::getThreeLetterCode`, such as `BEL`.
    pub fn three_letter_code(&self) -> Option<&str> {
        self.0.base.three_letter_code()
    }

    /// The numeric code of `Galahad\LaravelAddressing\Entity\Country::getNumericCode`, such as `056`.
    pub fn numeric_code(&self) -> Option<&str> {
        self.0.base.numeric_code()
    }

    /// The currency code of `Galahad\LaravelAddressing\Entity\Country::getCurrencyCode`, such as `EUR`.
    pub fn currency_code(&self) -> Option<&str> {
        self.0.base.currency_code()
    }

    /// The time zones of `Galahad\LaravelAddressing\Entity\Country::getTimezones`, such as `Europe/Brussels`.
    pub fn timezones(&self) -> &[String] {
        self.0.base.timezones()
    }

    /// The resolved name locale of `Galahad\LaravelAddressing\Entity\Country::getLocale`, such as `en`.
    pub fn locale(&self) -> &str {
        self.0.base.locale()
    }

    /// The format returned by `Galahad\LaravelAddressing\Entity\Country::addressFormat`.
    pub fn address_format(&self) -> &AddressFormat {
        &self.0.format
    }

    /// The label from `Galahad\LaravelAddressing\Entity\Country::getAdministrativeAreaLabel`, such as `state`.
    pub fn administrative_area_label(&self) -> Option<&'static str> {
        self.address_format()
            .administrative_area_type()
            .map(|label| label.as_str())
    }

    /// The label from `Galahad\LaravelAddressing\Entity\Country::getLocalityLabel`, such as `city`.
    pub fn locality_label(&self) -> Option<&'static str> {
        self.address_format().locality_type().map(|label| label.as_str())
    }

    /// The first-level subdivisions of `Galahad\LaravelAddressing\Entity\Country::administrativeAreas`.
    pub fn administrative_areas(&self) -> SubdivisionCollection {
        self.try_administrative_areas()
            .unwrap_or_else(|_| SubdivisionCollection::new(self.clone(), None, Vec::new()))
    }

    pub(crate) fn try_administrative_areas(&self) -> Result<SubdivisionCollection, core::Error> {
        let areas = SubdivisionRepository::new().get_all(&[self.country_code()])?;
        Ok(SubdivisionCollection::new(self.clone(), None, areas))
    }

    /// Looks up a code as in `Galahad\LaravelAddressing\Entity\Country::administrativeArea`.
    pub fn administrative_area(&self, code: &str) -> Option<AdministrativeArea> {
        self.administrative_areas().by_code(code).cloned()
    }

    /// Looks up a code as in `Galahad\LaravelAddressing\Entity\Country::administrativeAreaOrFail`.
    ///
    /// # Errors
    ///
    /// Returns [`AdapterError::AdministrativeAreaNotFound`] for an unknown code and propagates repository failures.
    pub fn administrative_area_or_fail(&self, code: &str) -> Result<AdministrativeArea, AdapterError> {
        self.try_administrative_areas()?
            .by_code(code)
            .cloned()
            .ok_or_else(|| AdapterError::AdministrativeAreaNotFound {
                country_code: self.country_code().into(),
                code: code.into(),
            })
    }

    /// Looks up a name as in `Galahad\LaravelAddressing\Entity\Country::administrativeAreaByName`.
    pub fn administrative_area_by_name(&self, name: &str) -> Option<AdministrativeArea> {
        self.administrative_areas().by_name(name).cloned()
    }

    /// Searches by code, then name, as in `Galahad\LaravelAddressing\Entity\Country::findAdministrativeArea`.
    pub fn find_administrative_area(&self, input: &str) -> Option<AdministrativeArea> {
        let areas = self.administrative_areas();
        areas.by_code(input).or_else(|| areas.by_name(input)).cloned()
    }

    /// Compares the ISO codes as in `Galahad\LaravelAddressing\Entity\Country::is`.
    pub fn is(&self, other: Option<&Self>) -> bool {
        other.is_some_and(|other| self.country_code() == other.country_code())
    }
}

/// Read-only wrapper for `Galahad\LaravelAddressing\Entity\Subdivision`.
///
/// ```
/// use laravel_rust_addressing::Addressing;
/// let ontario = Addressing::new().country_or_fail("CA")?.administrative_area_or_fail("ON")?;
/// assert_eq!(ontario.country().name(), "Canada");
/// assert!(ontario.parent().is_none());
/// # Ok::<(), laravel_rust_addressing::AdapterError>(())
/// ```
#[derive(Clone, Debug)]
pub struct SubdivisionEntity {
    base: Subdivision,
    country: CountryEntity,
}

/// First-level `Galahad\LaravelAddressing\Entity\AdministrativeArea`, such as Ontario in Canada.
pub type AdministrativeArea = SubdivisionEntity;

impl SubdivisionEntity {
    /// The repository ID of `Galahad\LaravelAddressing\Entity\Subdivision::getId`.
    pub fn id(&self) -> &str {
        self.base.id()
    }

    /// The code of `Galahad\LaravelAddressing\Entity\Subdivision::getCode`, such as `ON`.
    pub fn code(&self) -> &str {
        self.base.code()
    }

    /// The local code of `Galahad\LaravelAddressing\Entity\Subdivision::getLocalCode`.
    pub fn local_code(&self) -> Option<&str> {
        self.base.local_code()
    }

    /// The name of `Galahad\LaravelAddressing\Entity\Subdivision::getName`, such as `Ontario`.
    pub fn name(&self) -> &str {
        self.base.name()
    }

    /// The local name of `Galahad\LaravelAddressing\Entity\Subdivision::getLocalName`.
    pub fn local_name(&self) -> Option<&str> {
        self.base.local_name()
    }

    /// The country code of `Galahad\LaravelAddressing\Entity\Subdivision::getCountryCode`, such as `CA`.
    pub fn country_code(&self) -> &str {
        self.base.country_code()
    }

    /// The owning country of `Galahad\LaravelAddressing\Entity\Subdivision::getCountry`.
    pub fn country(&self) -> &CountryEntity {
        &self.country
    }

    /// The parent of `Galahad\LaravelAddressing\Entity\Subdivision::getParent`, empty for first-level areas.
    pub fn parent(&self) -> Option<Self> {
        self.base.parent().ok().flatten().map(|base| Self {
            base,
            country: self.country.clone(),
        })
    }

    /// The pattern of `Galahad\LaravelAddressing\Entity\Subdivision::getPostalCodePattern`, falling back to the country.
    pub fn postal_code_pattern(&self) -> Option<&str> {
        self.base
            .postal_code_pattern()
            .or_else(|| self.country.address_format().postal_code_pattern())
    }

    /// The locale of `Galahad\LaravelAddressing\Entity\Subdivision::getLocale`, falling back to the country.
    pub fn locale(&self) -> &str {
        self.base.locale().unwrap_or_else(|| self.country.locale())
    }

    /// The child collection of `Galahad\LaravelAddressing\Entity\Subdivision::getChildren`.
    pub fn children(&self) -> SubdivisionCollection {
        SubdivisionCollection::new(
            self.country.clone(),
            Some(self.clone()),
            self.base.children().unwrap_or_default(),
        )
    }

    /// Compares codes, countries and parent chains as intended by `Galahad\LaravelAddressing\Entity\Subdivision::is`.
    pub fn is(&self, other: Option<&Self>) -> bool {
        other.is_some_and(|other| {
            self.code() == other.code()
                && self.country.is(Some(&other.country))
                && match (self.parent(), other.parent()) {
                    (None, None) => true,
                    (Some(parent), Some(other_parent)) => parent.is(Some(&other_parent)),
                    _ => false,
                }
        })
    }
}

/// Ordered equivalent of `Galahad\LaravelAddressing\Collection\CountryCollection`.
#[derive(Clone, Debug, Default)]
pub struct CountryCollection(Vec<CountryEntity>);

impl CountryCollection {
    /// Produces the ordered code-to-name map of `Galahad\LaravelAddressing\Collection\CountryCollection::toSelectArray`.
    ///
    /// ```
    /// let options = laravel_rust_addressing::Addressing::new().countries(None).to_select_array();
    /// assert_eq!(options.get("BE").map(String::as_str), Some("Belgium"));
    /// ```
    pub fn to_select_array(&self) -> IndexMap<String, String> {
        self.iter()
            .map(|country| (country.country_code().into(), country.name().into()))
            .collect()
    }
}

impl Deref for CountryCollection {
    type Target = [CountryEntity];

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl FromIterator<CountryEntity> for CountryCollection {
    fn from_iter<T: IntoIterator<Item = CountryEntity>>(iter: T) -> Self {
        Self(iter.into_iter().collect())
    }
}

/// Ordered equivalent of `Galahad\LaravelAddressing\Collection\SubdivisionCollection`.
#[derive(Clone, Debug)]
pub struct SubdivisionCollection {
    country: CountryEntity,
    parent: Option<SubdivisionEntity>,
    items: Vec<SubdivisionEntity>,
}

impl SubdivisionCollection {
    fn new(country: CountryEntity, parent: Option<SubdivisionEntity>, items: Vec<Subdivision>) -> Self {
        let items = items
            .into_iter()
            .map(|base| SubdivisionEntity {
                base,
                country: country.clone(),
            })
            .collect();
        Self {
            country,
            parent,
            items,
        }
    }

    pub(crate) fn by_code(&self, code: &str) -> Option<&SubdivisionEntity> {
        let uppercase = code.to_ascii_uppercase();
        self.iter()
            .find(|area| area.code() == uppercase)
            .or_else(|| self.iter().find(|area| area.code().eq_ignore_ascii_case(code)))
    }

    pub(crate) fn by_name(&self, name: &str) -> Option<&SubdivisionEntity> {
        self.iter().find(|area| area.name().eq_ignore_ascii_case(name))
    }

    /// The owning country of `Galahad\LaravelAddressing\Collection\SubdivisionCollection::getCountry`.
    pub fn country(&self) -> &CountryEntity {
        &self.country
    }

    /// The parent of `Galahad\LaravelAddressing\Collection\SubdivisionCollection::getParent`.
    pub fn parent(&self) -> Option<&SubdivisionEntity> {
        self.parent.as_ref()
    }

    /// Produces the ordered code-to-name map of `Galahad\LaravelAddressing\Collection\SubdivisionCollection::toSelectArray`.
    ///
    /// ```
    /// let canada = laravel_rust_addressing::Addressing::new().country_or_fail("CA")?;
    /// let options = canada.administrative_areas().to_select_array();
    /// assert_eq!(options.get("ON").map(String::as_str), Some("Ontario"));
    /// # Ok::<(), laravel_rust_addressing::AdapterError>(())
    /// ```
    pub fn to_select_array(&self) -> IndexMap<String, String> {
        self.iter()
            .map(|area| (area.code().into(), area.name().into()))
            .collect()
    }
}

impl Deref for SubdivisionCollection {
    type Target = [SubdivisionEntity];

    fn deref(&self) -> &Self::Target {
        &self.items
    }
}
