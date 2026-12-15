use crate::{Error, php_empty};

/// Locale utilities from `CommerceGuys\Addressing\Locale`.
///
/// ```
/// use laravel_rust_addressing_core::Locale;
/// assert_eq!(Locale::canonicalize("fr_be"), "fr-BE");
/// ```
pub struct Locale;

impl Locale {
    /// Standardizes case and separators as in `CommerceGuys\Addressing\Locale::canonicalize`.
    pub fn canonicalize(locale: &str) -> String {
        locale
            .replace('_', "-")
            .split('-')
            .enumerate()
            .map(|(index, part)| {
                if index == 0 {
                    part.to_ascii_lowercase()
                } else if part.len() == 4 {
                    let mut script = part.to_ascii_lowercase();
                    if let Some(first) = script.get_mut(..1) {
                        first.make_ascii_uppercase();
                    }
                    script
                } else {
                    part.to_ascii_uppercase()
                }
            })
            .collect::<Vec<_>>()
            .join("-")
    }

    /// Replaces aliases as in `CommerceGuys\Addressing\Locale::replaceAlias`.
    pub fn replace_alias(locale: &str) -> &str {
        match locale {
            "az-AZ" => "az-Latn-AZ",
            "bs-BA" => "bs-Latn-BA",
            "ha-GH" => "ha-Latn-GH",
            "ha-NE" => "ha-Latn-NE",
            "ha-NG" => "ha-Latn-NG",
            "in" => "id",
            "in-ID" => "id-ID",
            "iw" => "he",
            "iw-IL" => "he-IL",
            "kk-KZ" => "kk-Cyrl-KZ",
            "ks-IN" => "ks-Arab-IN",
            "ky-KG" => "ky-Cyrl-KG",
            "mn-MN" => "mn-Cyrl-MN",
            "mo" => "ro-MD",
            "ms-BN" => "ms-Latn-BN",
            "ms-MY" => "ms-Latn-MY",
            "ms-SG" => "ms-Latn-SG",
            "no" => "nb",
            "no-NO" => "nb-NO",
            "no-NO-NY" => "nn-NO",
            "pa-IN" => "pa-Guru-IN",
            "pa-PK" => "pa-Arab-PK",
            "sh" => "sr-Latn",
            "sh-BA" => "sr-Latn-BA",
            "sh-CS" => "sr-Latn-RS",
            "sh-YU" => "sr-Latn-RS",
            "shi-MA" => "shi-Tfng-MA",
            "sr-BA" => "sr-Cyrl-BA",
            "sr-ME" => "sr-Latn-ME",
            "sr-RS" => "sr-Cyrl-RS",
            "sr-XK" => "sr-Cyrl-XK",
            "tl" => "fil",
            "tl-PH" => "fil-PH",
            "tzm-MA" => "tzm-Latn-MA",
            "ug-CN" => "ug-Arab-CN",
            "uz-AF" => "uz-Arab-AF",
            "uz-UZ" => "uz-Latn-UZ",
            "vai-LR" => "vai-Vaii-LR",
            "zh-CN" => "zh-Hans-CN",
            "zh-HK" => "zh-Hant-HK",
            "zh-MO" => "zh-Hant-MO",
            "zh-SG" => "zh-Hans-SG",
            "zh-TW" => "zh-Hant-TW",
            _ => locale,
        }
    }

    /// Finds the parent as in `CommerceGuys\Addressing\Locale::getParent`.
    pub fn parent(locale: &str) -> Option<&str> {
        match locale {
            "en-150" | "en-AG" | "en-AI" | "en-AU" | "en-BB" | "en-BM" | "en-BS" | "en-BW" | "en-BZ"
            | "en-CC" | "en-CK" | "en-CM" | "en-CX" | "en-CY" | "en-DG" | "en-DM" | "en-ER" | "en-FJ"
            | "en-FK" | "en-FM" | "en-GB" | "en-GD" | "en-GG" | "en-GH" | "en-GI" | "en-GM" | "en-GS"
            | "en-GY" | "en-HK" | "en-ID" | "en-IE" | "en-IL" | "en-IM" | "en-IN" | "en-IO" | "en-JE"
            | "en-JM" | "en-KE" | "en-KI" | "en-KN" | "en-KY" | "en-LC" | "en-LR" | "en-LS" | "en-MG"
            | "en-MO" | "en-MS" | "en-MT" | "en-MU" | "en-MV" | "en-MW" | "en-MY" | "en-NA" | "en-NF"
            | "en-NG" | "en-NR" | "en-NU" | "en-NZ" | "en-PG" | "en-PK" | "en-PN" | "en-PW" | "en-RW"
            | "en-SB" | "en-SC" | "en-SD" | "en-SG" | "en-SH" | "en-SL" | "en-SS" | "en-SX" | "en-SZ"
            | "en-TC" | "en-TK" | "en-TO" | "en-TT" | "en-TV" | "en-TZ" | "en-UG" | "en-VC" | "en-VG"
            | "en-VU" | "en-WS" | "en-ZA" | "en-ZM" | "en-ZW" => Some("en-001"),
            "en-AT" | "en-BE" | "en-CH" | "en-CZ" | "en-DE" | "en-DK" | "en-ES" | "en-FI" | "en-FR"
            | "en-HU" | "en-IT" | "en-NL" | "en-NO" | "en-PL" | "en-PT" | "en-RO" | "en-SE" | "en-SI"
            | "en-SK" => Some("en-150"),
            "es-AR" | "es-BO" | "es-BR" | "es-BZ" | "es-CL" | "es-CO" | "es-CR" | "es-CU" | "es-DO"
            | "es-EC" | "es-GT" | "es-HN" | "es-MX" | "es-NI" | "es-PA" | "es-PE" | "es-PR" | "es-PY"
            | "es-SV" | "es-US" | "es-UY" | "es-VE" => Some("es-419"),
            "hi-Latn" | "az-Arab" | "az-Cyrl" | "bal-Latn" | "blt-Latn" | "bs-Cyrl" | "byn-Latn"
            | "en-Dsrt" | "en-Shaw" | "iu-Latn" | "kk-Arab" | "ks-Deva" | "ku-Arab" | "ky-Arab"
            | "ky-Latn" | "ml-Arab" | "mn-Mong" | "mni-Mtei" | "ms-Arab" | "pa-Arab" | "sat-Deva"
            | "sd-Deva" | "sd-Khoj" | "sd-Sind" | "so-Arab" | "sr-Latn" | "sw-Arab" | "tg-Arab"
            | "uz-Arab" | "uz-Cyrl" | "yue-Hans" | "zh-Hant" => None,
            "ht" => Some("fr-HT"),
            "nb" | "nn" => Some("no"),
            "pt-AO" | "pt-CH" | "pt-CV" | "pt-GQ" | "pt-GW" | "pt-LU" | "pt-MO" | "pt-MZ" | "pt-ST"
            | "pt-TL" => Some("pt-PT"),
            "zh-Hant-MO" => Some("zh-Hant-HK"),
            _ => locale
                .rsplit_once('-')
                .map(|(parent, _)| parent)
                .filter(|parent| *parent != "und"),
        }
    }

    /// Lists candidates in fallback order as in `CommerceGuys\Addressing\Locale::getCandidates`.
    pub fn candidates<'a>(locale: &'a str, fallback: Option<&'a str>) -> Vec<&'a str> {
        let mut candidates = Vec::new();
        for start in [Some(Self::replace_alias(locale)), fallback]
            .into_iter()
            .flatten()
        {
            if !candidates.contains(&start) {
                candidates.push(start);
            }
            let mut current = start;
            while let Some(parent) = Self::parent(current).filter(|p| !php_empty(p)) {
                if !candidates.contains(&parent) {
                    candidates.push(parent);
                }
                current = parent;
            }
        }
        candidates
    }

    /// Compares canonical locale tags as in `CommerceGuys\Addressing\Locale::match`.
    pub fn matches(first: &str, second: &str) -> bool {
        !php_empty(first) && !php_empty(second) && Self::canonicalize(first) == Self::canonicalize(second)
    }

    /// Checks for a common candidate as in `CommerceGuys\Addressing\Locale::matchCandidates`.
    pub fn match_candidates(first: Option<&str>, second: Option<&str>) -> bool {
        let (Some(first), Some(second)) = (first, second) else {
            return false;
        };
        if php_empty(first) || php_empty(second) {
            return false;
        }
        let first = Self::canonicalize(first);
        let second = Self::canonicalize(second);
        let second_candidates = Self::candidates(&second, None);
        Self::candidates(&first, None)
            .iter()
            .any(|candidate| second_candidates.contains(candidate))
    }

    /// Selects the first available locale as in `CommerceGuys\Addressing\Locale::resolve`.
    pub fn resolve(
        available: &[impl AsRef<str>],
        locale: &str,
        fallback: Option<&str>,
    ) -> Result<String, Error> {
        Self::resolve_if(locale, fallback, |candidate| {
            available.iter().any(|item| item.as_ref() == candidate)
        })
    }

    pub(crate) fn resolve_if(
        locale: &str,
        fallback: Option<&str>,
        available: impl Fn(&str) -> bool,
    ) -> Result<String, Error> {
        let locale = Self::canonicalize(locale);
        for candidate in Self::candidates(&locale, fallback) {
            if available(candidate) {
                if php_empty(candidate) {
                    break;
                }
                return Ok(candidate.to_owned());
            }
        }
        Err(Error::UnknownLocale(locale))
    }
}
