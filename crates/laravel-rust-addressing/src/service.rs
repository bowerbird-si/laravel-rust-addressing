use laravel::{container::Registrar, foundation::ServiceProvider};

use crate::core::{
    self, AddressFormatRepository, CountryRepository, DefaultFormatter, PostalLabelFormatter,
    SubdivisionRepository,
};
use crate::{AddressingConfig, CountryCollection, CountryEntity, routes};

/// Lookup failures from `Galahad\LaravelAddressing\Exceptions` and the underlying repositories.
#[derive(Clone, Debug, Eq, PartialEq, thiserror::Error)]
#[non_exhaustive]
pub enum AdapterError {
    /// `Galahad\LaravelAddressing\Exceptions\CountryNotFoundException`.
    #[error("Unable to find country '{code}'.")]
    CountryNotFound {
        /// The code passed to `Galahad\LaravelAddressing\LaravelAddressing::countryOrFail`.
        code: String,
    },
    /// `Galahad\LaravelAddressing\Exceptions\AdministrativeAreaNotFoundException`.
    #[error("Unable to find administrative area '{code}' in country '{country_code}'.")]
    AdministrativeAreaNotFound {
        /// The country searched by `Galahad\LaravelAddressing\Entity\Country::administrativeAreaOrFail`.
        country_code: String,
        /// The code passed to `Galahad\LaravelAddressing\Entity\Country::administrativeAreaOrFail`.
        code: String,
    },
    /// A repository error raised by the dependencies of `Galahad\LaravelAddressing\LaravelAddressing`.
    #[error(transparent)]
    Repository(#[from] core::Error),
}

/// Injectable equivalent of `Galahad\LaravelAddressing\LaravelAddressing`.
///
/// ```
/// use laravel_rust_addressing::Addressing;
/// let addressing = Addressing::with_locales("nl", "en");
/// assert_eq!(addressing.country("be").as_ref().map(|country| country.name()), Some("België"));
/// ```
#[derive(Clone, Debug)]
pub struct Addressing {
    locale: String,
    follow_language: bool,
    countries: CountryRepository,
    formats: AddressFormatRepository,
    subdivisions: SubdivisionRepository,
}

impl Default for Addressing {
    fn default() -> Self {
        Self::new()
    }
}

impl Addressing {
    /// Creates `Galahad\LaravelAddressing\LaravelAddressing` with English defaults.
    pub fn new() -> Self {
        Self::with_locales("en", "en")
    }

    /// Sets the locales of `Galahad\LaravelAddressing\LaravelAddressing::__construct`.
    pub fn with_locales(locale: impl Into<String>, fallback_locale: impl Into<String>) -> Self {
        let locale = locale.into();
        Self {
            countries: CountryRepository::with_locales(&locale, fallback_locale),
            locale,
            follow_language: false,
            formats: AddressFormatRepository::new(),
            subdivisions: SubdivisionRepository::new(),
        }
    }

    pub(crate) fn locale(&self) -> String {
        if self.follow_language && laravel::context::Context::current().is_some() {
            laravel::lang::locale()
        } else {
            self.locale.clone()
        }
    }

    /// Looks up a code as in `Galahad\LaravelAddressing\LaravelAddressing::country`.
    pub fn country(&self, code: &str) -> Option<CountryEntity> {
        self.country_in_locale(code, None)
    }

    /// Looks up a localized country as in `Galahad\LaravelAddressing\LaravelAddressing::country`.
    pub fn country_in_locale(&self, code: &str, locale: Option<&str>) -> Option<CountryEntity> {
        self.try_country(code, locale).ok()
    }

    /// Looks up a code as in `Galahad\LaravelAddressing\LaravelAddressing::countryOrFail`.
    ///
    /// # Errors
    ///
    /// Returns [`AdapterError::CountryNotFound`] for an unknown code and propagates repository failures.
    pub fn country_or_fail(&self, code: &str) -> Result<CountryEntity, AdapterError> {
        self.try_country(code, None)
    }

    pub(crate) fn try_country(
        &self,
        code: &str,
        locale: Option<&str>,
    ) -> Result<CountryEntity, AdapterError> {
        let base = match self.countries.get(code, Some(locale.unwrap_or(&self.locale()))) {
            Err(core::Error::UnknownCountry(_)) => {
                return Err(AdapterError::CountryNotFound { code: code.into() });
            }
            result => result?,
        };
        let format = self.formats.get(base.country_code())?;
        Ok(CountryEntity::new(base, format))
    }

    /// Lists localized countries as in `Galahad\LaravelAddressing\LaravelAddressing::countries`.
    ///
    /// Each call uses the requested locale. The repository supplies the collation order.
    pub fn countries(&self, locale: Option<&str>) -> CountryCollection {
        self.try_countries(locale).unwrap_or_default()
    }

    pub(crate) fn try_countries(&self, locale: Option<&str>) -> Result<CountryCollection, core::Error> {
        self.countries
            .get_all(Some(locale.unwrap_or(&self.locale())))?
            .into_iter()
            .map(|base| {
                let format = self.formats.get(base.country_code())?;
                Ok(CountryEntity::new(base, format))
            })
            .collect()
    }

    /// Looks up a full name as in `Galahad\LaravelAddressing\LaravelAddressing::countryByName`.
    pub fn country_by_name(&self, name: &str) -> Option<CountryEntity> {
        let countries = self.countries.get_list(Some(&self.locale())).ok()?;
        let (code, _) = countries
            .iter()
            .find(|(_, candidate)| candidate.eq_ignore_ascii_case(name))?;
        self.country(code)
    }

    /// Searches by code, then name, as in `Galahad\LaravelAddressing\LaravelAddressing::findCountry`.
    pub fn find_country(&self, input: &str) -> Option<CountryEntity> {
        self.country(input).or_else(|| self.country_by_name(input))
    }

    /// Returns the display formatter installed alongside `Galahad\LaravelAddressing\LaravelAddressing`.
    pub fn default_formatter(&self) -> DefaultFormatter {
        DefaultFormatter::with_repositories(self.formats, self.countries.clone(), self.subdivisions)
    }

    /// Returns the postal label formatter installed alongside `Galahad\LaravelAddressing\LaravelAddressing`.
    pub fn postal_label_formatter(&self) -> PostalLabelFormatter {
        PostalLabelFormatter::with_repositories(self.formats, self.countries.clone(), self.subdivisions)
    }

    /// Returns the format repository of `Galahad\LaravelAddressing\LaravelAddressing`.
    pub fn address_format_repository(&self) -> &AddressFormatRepository {
        &self.formats
    }

    /// Returns the country repository of `Galahad\LaravelAddressing\LaravelAddressing`.
    pub fn country_repository(&self) -> &CountryRepository {
        &self.countries
    }

    /// Returns the subdivision repository of `Galahad\LaravelAddressing\LaravelAddressing`.
    pub fn subdivision_repository(&self) -> &SubdivisionRepository {
        &self.subdivisions
    }
}

/// Registers the config, singleton and routes of `Galahad\LaravelAddressing\Support\AddressingServiceProvider`.
///
/// ```
/// use laravel::Application;
/// use laravel_rust_addressing::AddressingServiceProvider;
/// let _builder = Application::configure().with_providers(|providers| {
///     providers.add(AddressingServiceProvider);
/// });
/// ```
#[derive(Clone, Copy, Debug, Default)]
pub struct AddressingServiceProvider;

impl ServiceProvider for AddressingServiceProvider {
    fn config(&self, config: &mut laravel::config::Config, env: &laravel::config::Env) {
        config.discover(env!("CARGO_CRATE_NAME"), env);
        // Resolve inherited values after the application's with_config callbacks.
        let settings = config.section_mut::<AddressingConfig>();
        settings.locale = env.get("ADDRESSING_LOCALE").unwrap_or_default();
        settings.fallback_locale = env.get("ADDRESSING_FALLBACK_LOCALE").unwrap_or_default();
    }

    fn register(&self, app: &mut Registrar) {
        let config = app.config().section::<AddressingConfig>().clone();
        let app_config = &app.config().app;
        let follow = config.locale.is_empty();
        let locale = if follow {
            app_config.locale.clone()
        } else {
            config.locale
        };
        let fallback = if config.fallback_locale.is_empty() {
            app_config.fallback_locale.clone()
        } else {
            config.fallback_locale
        };
        let mut service = Addressing::with_locales(locale, fallback);
        service.follow_language = follow;
        app.instance(service);
        if config.routes_enabled {
            routes::register_routes(app, &config.routes_prefix);
        }
    }
}

/// Calls `Galahad\LaravelAddressing\Support\Facades\Addressing::country` on the application singleton.
pub async fn country(code: &str) -> laravel::Result<Option<CountryEntity>> {
    Ok(laravel::resolve::<Addressing>().await?.country(code))
}

/// Calls `Galahad\LaravelAddressing\Support\Facades\Addressing::countryOrFail` on the application singleton.
pub async fn country_or_fail(code: &str) -> laravel::Result<CountryEntity> {
    Ok(laravel::resolve::<Addressing>().await?.country_or_fail(code)?)
}

/// Calls `Galahad\LaravelAddressing\Support\Facades\Addressing::countries` on the application singleton.
pub async fn countries(locale: Option<&str>) -> laravel::Result<CountryCollection> {
    Ok(laravel::resolve::<Addressing>().await?.try_countries(locale)?)
}

/// Calls `Galahad\LaravelAddressing\Support\Facades\Addressing::countryByName` on the application singleton.
pub async fn country_by_name(name: &str) -> laravel::Result<Option<CountryEntity>> {
    Ok(laravel::resolve::<Addressing>().await?.country_by_name(name))
}

/// Calls `Galahad\LaravelAddressing\Support\Facades\Addressing::findCountry` on the application singleton.
pub async fn find_country(input: &str) -> laravel::Result<Option<CountryEntity>> {
    Ok(laravel::resolve::<Addressing>().await?.find_country(input))
}
