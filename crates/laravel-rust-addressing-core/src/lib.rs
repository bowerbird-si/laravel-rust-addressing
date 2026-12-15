//! Framework-free equivalents of `CommerceGuys\Addressing` address values and services.
//!
//! ```
//! use laravel_rust_addressing_core::{Address, DefaultFormatter, DefaultFormatOptions};
//! let address = Address::default().with_country_code("BE").with_locality("Brussel");
//! let output = DefaultFormatter::new().format(&address, &DefaultFormatOptions::default())?;
//! assert!(output.contains("Belgium"));
//! # Ok::<(), laravel_rust_addressing_core::Error>(())
//! ```
#![forbid(unsafe_code)]
#![deny(missing_docs)]

mod address;
mod country;
mod fields;
mod format;
mod formatter;
mod locale;
mod postal;
mod subdivision;
mod validation;
mod zone;

pub use address::Address;
pub use country::{Country, CountryRepository};
pub use fields::{
    AddressField, AdministrativeAreaType, DependentLocalityType, FieldOverride, FieldOverrides, LocalityType,
    PostalCodeType,
};
pub use format::{AddressFormat, AddressFormatHelper, AddressFormatRepository};
pub use formatter::{
    DefaultFormatOptions, DefaultFormatter, HtmlAttributeValue, PostalLabelFormatOptions,
    PostalLabelFormatter,
};
pub use locale::Locale;
pub use postal::PostalCodeHelper;
pub use subdivision::{Subdivision, SubdivisionRepository, SubdivisionUpdater};
pub use validation::{
    AddressValidationOptions, AddressViolation, validate_address, validate_country, validate_postal_code,
};
pub use zone::{Zone, ZoneTerritory};

use flate2::read::GzDecoder;
use serde::de::DeserializeOwned;
use std::sync::OnceLock;

/// Errors from `CommerceGuys\Addressing` services and loading their embedded definitions.
#[derive(Clone, Debug, Eq, PartialEq, thiserror::Error)]
#[non_exhaustive]
pub enum Error {
    /// A locale could not be resolved, as in `CommerceGuys\Addressing\Exception\UnknownLocaleException`.
    #[error("{0}")]
    UnknownLocale(String),
    /// A country does not exist, as in `CommerceGuys\Addressing\Exception\UnknownCountryException`.
    #[error("{0}")]
    UnknownCountry(String),
    /// A value is outside the constants accepted by `CommerceGuys\Addressing\AbstractEnum::assertExists`.
    #[error("Unknown addressing constant {0:?}")]
    UnknownConstant(String),
    /// A required property is empty, as in `CommerceGuys\Addressing\Zone\Zone::__construct`.
    #[error("Missing required property \"{0}\".")]
    MissingProperty(&'static str),
    /// No country or subdivision was supplied to `CommerceGuys\Addressing\Subdivision\SubdivisionRepository::get`.
    #[error("The $parents argument must not be empty.")]
    EmptyParents,
    /// The origin required by `CommerceGuys\Addressing\Formatter\PostalLabelFormatter::format` is empty.
    #[error("The origin_country option can't be empty.")]
    EmptyOrigin,
    /// An embedded definition from a `CommerceGuys\Addressing` repository could not be loaded.
    #[error("Invalid embedded {0} data: {1}")]
    Data(&'static str, String),
}

fn data<T: DeserializeOwned>(
    cache: &'static OnceLock<Result<T, Error>>,
    name: &'static str,
    bytes: &[u8],
) -> Result<&'static T, Error> {
    cache
        .get_or_init(|| {
            serde_json::from_reader(GzDecoder::new(bytes))
                .map_err(|error| Error::Data(name, error.to_string()))
        })
        .as_ref()
        .map_err(Clone::clone)
}

// PHP empty() treats the string "0" as empty.
fn php_empty(value: &str) -> bool {
    value.is_empty() || value == "0"
}

#[cfg(test)]
mod tests;
