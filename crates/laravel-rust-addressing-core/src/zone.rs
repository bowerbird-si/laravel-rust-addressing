use crate::{Address, Error, PostalCodeHelper, php_empty};

/// Address matching from `CommerceGuys\Addressing\Zone\ZoneTerritory`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ZoneTerritory {
    country_code: String,
    administrative_area: Option<String>,
    locality: Option<String>,
    dependent_locality: Option<String>,
    included_postal_codes: Option<String>,
    excluded_postal_codes: Option<String>,
}

impl ZoneTerritory {
    /// Creates a territory as in `CommerceGuys\Addressing\Zone\ZoneTerritory::__construct`.
    pub fn new(country_code: impl Into<String>) -> Result<Self, Error> {
        let country_code = country_code.into();
        if php_empty(&country_code) {
            return Err(Error::MissingProperty("country_code"));
        }
        Ok(Self {
            country_code,
            administrative_area: None,
            locality: None,
            dependent_locality: None,
            included_postal_codes: None,
            excluded_postal_codes: None,
        })
    }

    /// Checks the address as in `CommerceGuys\Addressing\Zone\ZoneTerritory::match`.
    pub fn matches(&self, address: &Address) -> bool {
        self.country_code == address.country_code()
            && self
                .administrative_area()
                .is_none_or(|value| value == address.administrative_area())
            && self.locality().is_none_or(|value| value == address.locality())
            && self
                .dependent_locality()
                .is_none_or(|value| value == address.dependent_locality())
            && PostalCodeHelper::matches(
                address.postal_code(),
                self.included_postal_codes(),
                self.excluded_postal_codes(),
            )
    }

    /// Returns the country from `CommerceGuys\Addressing\Zone\ZoneTerritory::getCountryCode`.
    pub fn country_code(&self) -> &str {
        &self.country_code
    }

    /// Returns the filter from `CommerceGuys\Addressing\Zone\ZoneTerritory::getAdministrativeArea`.
    pub fn administrative_area(&self) -> Option<&str> {
        self.administrative_area.as_deref()
    }

    /// Sets the `administrative_area` filter accepted by `CommerceGuys\Addressing\Zone\ZoneTerritory::__construct`.
    #[must_use]
    pub fn with_administrative_area(mut self, value: impl Into<String>) -> Self {
        let value = value.into();
        self.administrative_area = (!php_empty(&value)).then_some(value);
        self
    }

    /// Returns the filter from `CommerceGuys\Addressing\Zone\ZoneTerritory::getLocality`.
    pub fn locality(&self) -> Option<&str> {
        self.locality.as_deref()
    }

    /// Sets the `locality` filter accepted by `CommerceGuys\Addressing\Zone\ZoneTerritory::__construct`.
    #[must_use]
    pub fn with_locality(mut self, value: impl Into<String>) -> Self {
        let value = value.into();
        self.locality = (!php_empty(&value)).then_some(value);
        self
    }

    /// Returns the filter from `CommerceGuys\Addressing\Zone\ZoneTerritory::getDependentLocality`.
    pub fn dependent_locality(&self) -> Option<&str> {
        self.dependent_locality.as_deref()
    }

    /// Sets the `dependent_locality` filter accepted by `CommerceGuys\Addressing\Zone\ZoneTerritory::__construct`.
    #[must_use]
    pub fn with_dependent_locality(mut self, value: impl Into<String>) -> Self {
        let value = value.into();
        self.dependent_locality = (!php_empty(&value)).then_some(value);
        self
    }

    /// Returns the filter from `CommerceGuys\Addressing\Zone\ZoneTerritory::getIncludedPostalCodes`.
    pub fn included_postal_codes(&self) -> Option<&str> {
        self.included_postal_codes.as_deref()
    }

    /// Sets the `included_postal_codes` filter accepted by `CommerceGuys\Addressing\Zone\ZoneTerritory::__construct`.
    #[must_use]
    pub fn with_included_postal_codes(mut self, value: impl Into<String>) -> Self {
        let value = value.into();
        self.included_postal_codes = (!php_empty(&value)).then_some(value);
        self
    }

    /// Returns the filter from `CommerceGuys\Addressing\Zone\ZoneTerritory::getExcludedPostalCodes`.
    pub fn excluded_postal_codes(&self) -> Option<&str> {
        self.excluded_postal_codes.as_deref()
    }

    /// Sets the `excluded_postal_codes` filter accepted by `CommerceGuys\Addressing\Zone\ZoneTerritory::__construct`.
    #[must_use]
    pub fn with_excluded_postal_codes(mut self, value: impl Into<String>) -> Self {
        let value = value.into();
        self.excluded_postal_codes = (!php_empty(&value)).then_some(value);
        self
    }
}

/// A union of territories as in `CommerceGuys\Addressing\Zone\Zone`.
///
/// ```
/// use laravel_rust_addressing_core::{Address, Zone, ZoneTerritory};
/// let zone = Zone::new("benelux", "Benelux", vec![
///     ZoneTerritory::new("BE")?, ZoneTerritory::new("NL")?, ZoneTerritory::new("LU")?,
/// ])?;
/// assert!(zone.matches(&Address::default().with_country_code("BE")));
/// # Ok::<(), laravel_rust_addressing_core::Error>(())
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Zone {
    id: String,
    label: String,
    territories: Vec<ZoneTerritory>,
}

impl Zone {
    /// Creates a zone as in `CommerceGuys\Addressing\Zone\Zone::__construct`.
    pub fn new(
        id: impl Into<String>,
        label: impl Into<String>,
        territories: Vec<ZoneTerritory>,
    ) -> Result<Self, Error> {
        let (id, label) = (id.into(), label.into());
        if php_empty(&id) {
            return Err(Error::MissingProperty("id"));
        }
        if php_empty(&label) {
            return Err(Error::MissingProperty("label"));
        }
        if territories.is_empty() {
            return Err(Error::MissingProperty("territories"));
        }
        Ok(Self {
            id,
            label,
            territories,
        })
    }

    /// Returns the identifier from `CommerceGuys\Addressing\Zone\Zone::getId`.
    pub fn id(&self) -> &str {
        &self.id
    }

    /// Returns the display label from `CommerceGuys\Addressing\Zone\Zone::getLabel`.
    pub fn label(&self) -> &str {
        &self.label
    }

    /// Returns the territories from `CommerceGuys\Addressing\Zone\Zone::getTerritories`.
    pub fn territories(&self) -> &[ZoneTerritory] {
        &self.territories
    }

    /// Checks for a matching territory as in `CommerceGuys\Addressing\Zone\Zone::match`.
    pub fn matches(&self, address: &Address) -> bool {
        self.territories
            .iter()
            .any(|territory| territory.matches(address))
    }
}
