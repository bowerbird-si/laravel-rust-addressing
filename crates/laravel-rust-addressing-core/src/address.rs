use crate::AddressField;
use serde::{Deserialize, Serialize};

/// Address value from `CommerceGuys\Addressing\Address`.
///
/// ```
/// use laravel_rust_addressing_core::Address;
/// assert_eq!(Address::default().with_country_code("BE").country_code(), "BE");
/// ```
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Address {
    country_code: String,
    administrative_area: String,
    locality: String,
    dependent_locality: String,
    postal_code: String,
    sorting_code: String,
    address_line1: String,
    address_line2: String,
    address_line3: String,
    organization: String,
    given_name: String,
    additional_name: String,
    family_name: String,
    locale: String,
}

impl Default for Address {
    fn default() -> Self {
        Self {
            country_code: String::new(),
            administrative_area: String::new(),
            locality: String::new(),
            dependent_locality: String::new(),
            postal_code: String::new(),
            sorting_code: String::new(),
            address_line1: String::new(),
            address_line2: String::new(),
            address_line3: String::new(),
            organization: String::new(),
            given_name: String::new(),
            additional_name: String::new(),
            family_name: String::new(),
            locale: "und".into(),
        }
    }
}

impl Address {
    /// Reads the value returned by `CommerceGuys\Addressing\Address::getCountryCode`.
    pub fn country_code(&self) -> &str {
        &self.country_code
    }

    /// Sets the value accepted by `CommerceGuys\Addressing\Address::withCountryCode`.
    #[must_use]
    pub fn with_country_code(mut self, value: impl Into<String>) -> Self {
        self.country_code = value.into();
        self
    }

    /// Reads the value returned by `CommerceGuys\Addressing\Address::getAdministrativeArea`.
    pub fn administrative_area(&self) -> &str {
        &self.administrative_area
    }

    /// Sets the value accepted by `CommerceGuys\Addressing\Address::withAdministrativeArea`.
    #[must_use]
    pub fn with_administrative_area(mut self, value: impl Into<String>) -> Self {
        self.administrative_area = value.into();
        self
    }

    /// Reads the value returned by `CommerceGuys\Addressing\Address::getLocality`.
    pub fn locality(&self) -> &str {
        &self.locality
    }

    /// Sets the value accepted by `CommerceGuys\Addressing\Address::withLocality`.
    #[must_use]
    pub fn with_locality(mut self, value: impl Into<String>) -> Self {
        self.locality = value.into();
        self
    }

    /// Reads the value returned by `CommerceGuys\Addressing\Address::getDependentLocality`.
    pub fn dependent_locality(&self) -> &str {
        &self.dependent_locality
    }

    /// Sets the value accepted by `CommerceGuys\Addressing\Address::withDependentLocality`.
    #[must_use]
    pub fn with_dependent_locality(mut self, value: impl Into<String>) -> Self {
        self.dependent_locality = value.into();
        self
    }

    /// Reads the value returned by `CommerceGuys\Addressing\Address::getPostalCode`.
    pub fn postal_code(&self) -> &str {
        &self.postal_code
    }

    /// Sets the value accepted by `CommerceGuys\Addressing\Address::withPostalCode`.
    #[must_use]
    pub fn with_postal_code(mut self, value: impl Into<String>) -> Self {
        self.postal_code = value.into();
        self
    }

    /// Reads the value returned by `CommerceGuys\Addressing\Address::getSortingCode`.
    pub fn sorting_code(&self) -> &str {
        &self.sorting_code
    }

    /// Sets the value accepted by `CommerceGuys\Addressing\Address::withSortingCode`.
    #[must_use]
    pub fn with_sorting_code(mut self, value: impl Into<String>) -> Self {
        self.sorting_code = value.into();
        self
    }

    /// Reads the value returned by `CommerceGuys\Addressing\Address::getAddressLine1`.
    pub fn address_line1(&self) -> &str {
        &self.address_line1
    }

    /// Sets the value accepted by `CommerceGuys\Addressing\Address::withAddressLine1`.
    #[must_use]
    pub fn with_address_line1(mut self, value: impl Into<String>) -> Self {
        self.address_line1 = value.into();
        self
    }

    /// Reads the value returned by `CommerceGuys\Addressing\Address::getAddressLine2`.
    pub fn address_line2(&self) -> &str {
        &self.address_line2
    }

    /// Sets the value accepted by `CommerceGuys\Addressing\Address::withAddressLine2`.
    #[must_use]
    pub fn with_address_line2(mut self, value: impl Into<String>) -> Self {
        self.address_line2 = value.into();
        self
    }

    /// Reads the value returned by `CommerceGuys\Addressing\Address::getAddressLine3`.
    pub fn address_line3(&self) -> &str {
        &self.address_line3
    }

    /// Sets the value accepted by `CommerceGuys\Addressing\Address::withAddressLine3`.
    #[must_use]
    pub fn with_address_line3(mut self, value: impl Into<String>) -> Self {
        self.address_line3 = value.into();
        self
    }

    /// Reads the value returned by `CommerceGuys\Addressing\Address::getOrganization`.
    pub fn organization(&self) -> &str {
        &self.organization
    }

    /// Sets the value accepted by `CommerceGuys\Addressing\Address::withOrganization`.
    #[must_use]
    pub fn with_organization(mut self, value: impl Into<String>) -> Self {
        self.organization = value.into();
        self
    }

    /// Reads the value returned by `CommerceGuys\Addressing\Address::getGivenName`.
    pub fn given_name(&self) -> &str {
        &self.given_name
    }

    /// Sets the value accepted by `CommerceGuys\Addressing\Address::withGivenName`.
    #[must_use]
    pub fn with_given_name(mut self, value: impl Into<String>) -> Self {
        self.given_name = value.into();
        self
    }

    /// Reads the value returned by `CommerceGuys\Addressing\Address::getAdditionalName`.
    pub fn additional_name(&self) -> &str {
        &self.additional_name
    }

    /// Sets the value accepted by `CommerceGuys\Addressing\Address::withAdditionalName`.
    #[must_use]
    pub fn with_additional_name(mut self, value: impl Into<String>) -> Self {
        self.additional_name = value.into();
        self
    }

    /// Reads the value returned by `CommerceGuys\Addressing\Address::getFamilyName`.
    pub fn family_name(&self) -> &str {
        &self.family_name
    }

    /// Sets the value accepted by `CommerceGuys\Addressing\Address::withFamilyName`.
    #[must_use]
    pub fn with_family_name(mut self, value: impl Into<String>) -> Self {
        self.family_name = value.into();
        self
    }

    /// Reads the value returned by `CommerceGuys\Addressing\Address::getLocale`.
    pub fn locale(&self) -> &str {
        &self.locale
    }

    /// Sets the value accepted by `CommerceGuys\Addressing\Address::withLocale`.
    #[must_use]
    pub fn with_locale(mut self, value: impl Into<String>) -> Self {
        self.locale = value.into();
        self
    }

    /// Reads the address property identified by `CommerceGuys\Addressing\AddressFormat\AddressField`.
    pub fn value(&self, field: AddressField) -> &str {
        match field {
            AddressField::AdministrativeArea => self.administrative_area(),
            AddressField::Locality => self.locality(),
            AddressField::DependentLocality => self.dependent_locality(),
            AddressField::PostalCode => self.postal_code(),
            AddressField::SortingCode => self.sorting_code(),
            AddressField::AddressLine1 => self.address_line1(),
            AddressField::AddressLine2 => self.address_line2(),
            AddressField::AddressLine3 => self.address_line3(),
            AddressField::Organization => self.organization(),
            AddressField::GivenName => self.given_name(),
            AddressField::AdditionalName => self.additional_name(),
            AddressField::FamilyName => self.family_name(),
        }
    }
}
