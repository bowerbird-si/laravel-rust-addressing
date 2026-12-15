use laravel::config::Section;

/// Settings for `Galahad\LaravelAddressing\Support\AddressingServiceProvider`.
///
/// Laravel for Rust 0.3 has no locale fields in its built-in app section. This section reads
/// `APP_LOCALE` and `APP_FALLBACK_LOCALE` directly and exposes both for application overrides.
///
/// ```
/// use laravel::Application;
/// use laravel_rust_addressing::AddressingConfig;
///
/// let _builder = Application::configure().with_config(|config, _env| {
///     config.section_mut::<AddressingConfig>().routes_prefix = "addresses".into();
/// });
/// ```
#[derive(Clone, Debug, Section)]
#[non_exhaustive]
pub struct AddressingConfig {
    /// PHP `addressing.routes.enabled`, used by `Galahad\LaravelAddressing\Support\AddressingServiceProvider`.
    /// For example, set `ADDRESSING_ROUTES_ENABLED=false` to mount the routes manually.
    #[env("ADDRESSING_ROUTES_ENABLED", default = true)]
    pub routes_enabled: bool,
    /// PHP `addressing.routes.prefix`, used by `Galahad\LaravelAddressing\Support\AddressingServiceProvider`.
    /// For example, set `ADDRESSING_ROUTES_PREFIX=addresses` to serve `/addresses/countries`.
    #[env("ADDRESSING_ROUTES_PREFIX", default = "galahad/addressing")]
    pub routes_prefix: String,
    /// PHP `app.locale`, passed to `Galahad\LaravelAddressing\LaravelAddressing`.
    /// For example, `APP_LOCALE=nl` gives the country name `België`.
    #[env("APP_LOCALE", default = "en")]
    pub locale: String,
    /// PHP `app.fallback_locale`, passed to `Galahad\LaravelAddressing\LaravelAddressing`.
    /// For example, `APP_FALLBACK_LOCALE=en` uses English country names when the requested locale is unavailable.
    #[env("APP_FALLBACK_LOCALE", default = "en")]
    pub fallback_locale: String,
}
