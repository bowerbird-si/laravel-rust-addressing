//! Laravel for Rust adapter for galahad/laravel-addressing 4.0.0 (MIT).
//!
//! Provides the country and subdivision lookups, form validation, and JSON routes of
//! `Galahad\LaravelAddressing` with address data and formatters from [`core`].
#![forbid(unsafe_code)]
#![deny(missing_docs)]

mod config;
mod entities;
pub mod routes;
mod rules;
mod service;
pub mod translations;

/// Framework-free equivalents of the `CommerceGuys\Addressing` dependency of `Galahad\LaravelAddressing`.
pub use laravel_rust_addressing_core as core;

pub use config::AddressingConfig;
pub use entities::{
    AdministrativeArea, CountryCollection, CountryEntity, SubdivisionCollection, SubdivisionEntity,
};
pub use rules::{
    AdministrativeAreaCodeRule, AdministrativeAreaNameRule, AdministrativeAreaRule, CountryCodeRule,
    CountryNameRule, CountryRule, PostalCodeRule,
};
pub use service::{
    AdapterError, Addressing, AddressingServiceProvider, countries, country, country_by_name,
    country_or_fail, find_country,
};

/// The Rust adapter version for `Galahad\LaravelAddressing`.
///
/// ```
/// assert!(!laravel_rust_addressing::version().is_empty());
/// ```
pub fn version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_set() {
        assert_eq!(super::version(), env!("CARGO_PKG_VERSION"));
    }
}
