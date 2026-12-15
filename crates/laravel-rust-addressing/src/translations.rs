//! Validation messages from galahad/laravel-addressing 4.0.0 (MIT), `lang/{en,pt-br}/validation.php`.

use crate::core::Locale;

/// Renders a `Galahad\LaravelAddressing\Support\Validation\Rules` message with the given attribute and type.
///
/// Unknown locales use English. An unknown rule key returns the key itself.
///
/// ```
/// use laravel_rust_addressing::translations::validation_message;
/// assert_eq!(
///     validation_message("en", "administrative_area_code", "region", "state"),
///     "The region field is not a valid state code.",
/// );
/// ```
pub fn validation_message(locale: &str, key: &str, attribute: &str, area_or_postal_type: &str) -> String {
    let (english, portuguese) = match key {
        "country" => (
            "The :attribute field is not a valid country.",
            "O campo :attribute não possui um nome de país válido.",
        ),
        "country_name" => (
            "The :attribute field is not a valid country name.",
            "O campo :attribute não possui um nome de país válido.",
        ),
        "country_code" => (
            "The :attribute field is not a valid country code.",
            "O campo :attribute não possui um código de país válido.",
        ),
        "administrative_area" => (
            "The :attribute field is not a valid :type.",
            "O campo :attribute não possui uma área administrativa válida.",
        ),
        "administrative_area_code" => (
            "The :attribute field is not a valid :type code.",
            "O campo :attribute não possui um código válido de área administrativa.",
        ),
        "administrative_area_name" => (
            "The :attribute field is not a valid :type name.",
            "O campo :attribute não possui um nome válido de área administrativa.",
        ),
        "postal_code" => (
            "The :attribute field does not seem to be a valid :type.",
            "O campo :attribute para não ter um código postal válido.",
        ),
        _ => return key.to_owned(),
    };
    let template = if Locale::canonicalize(locale).eq_ignore_ascii_case("pt-br") {
        portuguese
    } else {
        english
    };
    template
        .replace(":type", area_or_postal_type)
        .replace(":attribute", attribute)
}
