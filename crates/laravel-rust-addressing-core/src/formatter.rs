use crate::{
    Address, AddressField, AddressFormatRepository, CountryRepository, Error, Locale, SubdivisionRepository,
    php_empty,
};
use std::collections::BTreeMap;

/// Attribute values from `CommerceGuys\Addressing\Formatter\DefaultFormatter::renderAttributes`.
#[derive(Clone, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum HtmlAttributeValue {
    /// A string attribute value passed to `CommerceGuys\Addressing\Formatter\DefaultFormatter::renderAttributes`.
    Single(String),
    /// An array joined with spaces by `CommerceGuys\Addressing\Formatter\DefaultFormatter::renderAttributes`.
    List(Vec<String>),
}

/// Options from `CommerceGuys\Addressing\Formatter\DefaultFormatter::format`.
#[derive(Clone, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub struct DefaultFormatOptions {
    /// Country-name locale from `CommerceGuys\Addressing\Formatter\DefaultFormatter::format`.
    pub locale: String,
    /// HTML output option from `CommerceGuys\Addressing\Formatter\DefaultFormatter::format`.
    pub html: bool,
    /// Trusted wrapper tag name from `CommerceGuys\Addressing\Formatter\DefaultFormatter::format`.
    pub html_tag: String,
    /// Trusted attribute names and escaped values from `CommerceGuys\Addressing\Formatter\DefaultFormatter::format`.
    pub html_attributes: Vec<(String, HtmlAttributeValue)>,
}

impl Default for DefaultFormatOptions {
    fn default() -> Self {
        Self {
            locale: "en".into(),
            html: true,
            html_tag: "p".into(),
            html_attributes: vec![("translate".into(), HtmlAttributeValue::Single("no".into()))],
        }
    }
}

/// Options from `CommerceGuys\Addressing\Formatter\PostalLabelFormatter::format`.
#[derive(Clone, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub struct PostalLabelFormatOptions {
    /// Display options from `CommerceGuys\Addressing\Formatter\PostalLabelFormatter::format`.
    pub display: DefaultFormatOptions,
    /// Mailing origin from `CommerceGuys\Addressing\Formatter\PostalLabelFormatter::format`.
    pub origin_country: String,
}

impl Default for PostalLabelFormatOptions {
    fn default() -> Self {
        Self {
            display: DefaultFormatOptions {
                html: false,
                ..DefaultFormatOptions::default()
            },
            origin_country: String::new(),
        }
    }
}

/// Display formatting from `CommerceGuys\Addressing\Formatter\DefaultFormatter`.
#[derive(Clone, Debug, Default)]
pub struct DefaultFormatter {
    formats: AddressFormatRepository,
    countries: CountryRepository,
    subdivisions: SubdivisionRepository,
}

impl DefaultFormatter {
    /// Uses the embedded repositories as in `CommerceGuys\Addressing\Formatter\DefaultFormatter::__construct`.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the repositories used by `CommerceGuys\Addressing\Formatter\DefaultFormatter::__construct`.
    pub fn with_repositories(
        formats: AddressFormatRepository,
        countries: CountryRepository,
        subdivisions: SubdivisionRepository,
    ) -> Self {
        Self {
            formats,
            countries,
            subdivisions,
        }
    }

    /// Renders the destination format as in `CommerceGuys\Addressing\Formatter\DefaultFormatter::format`.
    pub fn format(&self, address: &Address, options: &DefaultFormatOptions) -> Result<String, Error> {
        self.render(address, options, None)
    }

    fn render(
        &self,
        address: &Address,
        options: &DefaultFormatOptions,
        origin: Option<&str>,
    ) -> Result<String, Error> {
        let address_format = self.formats.get(address.country_code())?;
        let template = if Locale::match_candidates(address_format.locale(), Some(address.locale())) {
            format!("%country\n{}", address_format.local_format().unwrap_or_default())
        } else {
            format!("{}\n%country", address_format.format())
        };

        let (_, countries) = self.countries.resolve_list(Some(&options.locale))?;
        let code = address.country_code();
        let country = countries
            .iter()
            .find(|(key, _)| key == code)
            .map_or(code, |(_, name)| name);
        let mut country = country.to_owned();
        let mut values: BTreeMap<_, _> = AddressField::ALL
            .iter()
            .copied()
            .map(|field| (field, address.value(field).to_owned()))
            .collect();
        let mut parents = vec![code];

        for &field in address_format.subdivision_data_fields() {
            let value = address.value(field);
            if php_empty(value) {
                break;
            }
            let Some(subdivision) = self.subdivisions.get(value, &parents)? else {
                break;
            };
            let code = if Locale::match_candidates(Some(address.locale()), subdivision.locale()) {
                subdivision.local_code().unwrap_or_default()
            } else {
                subdivision.code()
            };
            values.insert(field, code.to_owned());
            if !subdivision.has_children() {
                break;
            }
            parents.push(value);
        }

        if let Some(origin) = origin {
            for field in address_format.uppercase_fields() {
                if let Some(value) = values.get_mut(field) {
                    *value = value.to_uppercase();
                }
            }
            if code == origin {
                country.clear();
            } else {
                if let Some(prefix) = address_format.postal_code_prefix()
                    && let Some(postal_code) = values.get_mut(&AddressField::PostalCode)
                {
                    postal_code.insert_str(0, prefix);
                }
                let (_, english) = self.countries.resolve_list(Some("en"))?;
                if let Some((_, name)) = english.iter().find(|(key, _)| key == code)
                    && country != *name
                {
                    country.push_str(" - ");
                    country.push_str(name);
                }
                country = country.to_uppercase();
            }
        }

        let mut replacements = BTreeMap::new();
        replacements.insert("country", render_value(&country, "country", options.html));
        for &field in address_format.used_fields() {
            let value = values.get(&field).map_or("", String::as_str);
            replacements.insert(
                field.as_str(),
                render_value(value, field.css_class(), options.html),
            );
        }
        let output = insert_values(&template, &replacements);
        let output = cleanup_output(&output);
        if options.html {
            let attributes = options
                .html_attributes
                .iter()
                .map(|(name, value)| {
                    let value = match value {
                        HtmlAttributeValue::Single(value) => escape_html(value),
                        HtmlAttributeValue::List(list) => escape_html(&list.join(" ")),
                    };
                    format!("{name}=\"{value}\"")
                })
                .collect::<Vec<_>>()
                .join(" ");
            Ok(format!(
                "<{tag} {attributes}>\n{}\n</{tag}>",
                nl2br(&output),
                tag = options.html_tag
            ))
        } else {
            Ok(output)
        }
    }
}

/// Mailing label formatting from `CommerceGuys\Addressing\Formatter\PostalLabelFormatter`.
#[derive(Clone, Debug, Default)]
pub struct PostalLabelFormatter {
    formatter: DefaultFormatter,
}

impl PostalLabelFormatter {
    /// Uses embedded repositories as in `CommerceGuys\Addressing\Formatter\PostalLabelFormatter::__construct`.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the repositories used by `CommerceGuys\Addressing\Formatter\PostalLabelFormatter::__construct`.
    pub fn with_repositories(
        formats: AddressFormatRepository,
        countries: CountryRepository,
        subdivisions: SubdivisionRepository,
    ) -> Self {
        Self {
            formatter: DefaultFormatter::with_repositories(formats, countries, subdivisions),
        }
    }

    /// Renders a mailing label as in `CommerceGuys\Addressing\Formatter\PostalLabelFormatter::format`.
    pub fn format(&self, address: &Address, options: &PostalLabelFormatOptions) -> Result<String, Error> {
        if php_empty(&options.origin_country) {
            return Err(Error::EmptyOrigin);
        }
        self.formatter
            .render(address, &options.display, Some(&options.origin_country))
    }
}

fn render_value(value: &str, class: &str, html: bool) -> String {
    if php_empty(value) {
        return String::new();
    }
    if html {
        format!("<span class=\"{class}\">{}</span>", escape_html(value))
    } else {
        strip_tags(value)
    }
}

fn escape_html(value: &str) -> String {
    let mut output = String::new();
    for character in value.chars() {
        match character {
            '&' => output.push_str("&amp;"),
            '"' => output.push_str("&quot;"),
            '\'' => output.push_str("&#039;"),
            '<' => output.push_str("&lt;"),
            '>' => output.push_str("&gt;"),
            _ => output.push(character),
        }
    }
    output
}

fn strip_tags(value: &str) -> String {
    let mut output = String::new();
    let mut characters = value.chars().peekable();
    while let Some(character) = characters.next() {
        match character {
            '\0' => (),
            '<' if !characters.peek().is_some_and(|c| php_space(*c)) => {
                if characters.clone().take(3).eq("!--".chars()) {
                    skip_comment(&mut characters);
                } else {
                    let processing = characters.peek() == Some(&'?')
                        && !characters
                            .clone()
                            .take(4)
                            .map(|c| c.to_ascii_lowercase())
                            .eq("?xml".chars());
                    skip_tag(&mut characters, processing);
                }
            }
            _ => output.push(character),
        }
    }
    output
}

fn skip_comment(characters: &mut impl Iterator<Item = char>) {
    let mut hyphens = 0;
    for character in characters.skip(3) {
        if character == '>' && hyphens >= 2 {
            break;
        }
        hyphens = if character == '-' { hyphens + 1 } else { 0 };
    }
}

fn skip_tag(characters: &mut impl Iterator<Item = char>, processing: bool) {
    let (mut depth, mut quote, mut previous) = (0usize, None, '<');
    for character in characters {
        if let Some(delimiter) = quote {
            if character == delimiter && (!processing || previous != '\\') {
                quote = None;
            }
        } else {
            match character {
                '\'' | '"' => quote = Some(character),
                '>' if processing && previous == '?' => break,
                '<' if !processing => depth += 1,
                '>' if !processing && depth == 0 => break,
                '>' if !processing => depth -= 1,
                _ => (),
            }
        }
        previous = character;
    }
}

fn insert_values(template: &str, replacements: &BTreeMap<&str, String>) -> String {
    let mut output = String::new();
    for (index, line) in template.split('\n').enumerate() {
        if index != 0 {
            output.push('\n');
        }
        let line_start = output.len();
        let mut separator = "";
        let mut skipped = false;
        let mut offset = 0;
        for (start, _) in line.match_indices('%') {
            let token_len = line[start + 1..]
                .bytes()
                .take_while(u8::is_ascii_alphanumeric)
                .count();
            if token_len == 0 {
                continue;
            }
            if !skipped {
                separator = &line[offset..start];
            }
            let end = start + 1 + token_len;
            let token = &line[start + 1..end];
            offset = end;
            match replacements.get(token) {
                None if !skipped => separator = &line[start..end],
                Some(value) if value.is_empty() => skipped = true,
                Some(value) => {
                    if output.len() != line_start || !skipped {
                        output.push_str(separator);
                    }
                    output.push_str(value);
                    skipped = false;
                }
                None => (),
            }
        }
    }
    output
}

fn php_space(character: char) -> bool {
    matches!(character, ' ' | '\t' | '\r' | '\n' | '\x0B' | '\x0C')
}

fn cleanup_output(output: &str) -> String {
    output
        .split('\n')
        .filter_map(|line| {
            let line = line.trim_matches([' ', '-', ',']);
            let mut cleaned = String::new();
            let mut characters = line.chars().peekable();
            while let Some(character) = characters.next() {
                if php_space(character) && characters.peek().is_some_and(|c| php_space(*c)) {
                    while characters.next_if(|c| php_space(*c)).is_some() {}
                    cleaned.push(' ');
                } else {
                    cleaned.push(character);
                }
            }
            (!php_empty(&cleaned)).then_some(cleaned)
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn nl2br(output: &str) -> String {
    let mut html = String::new();
    let mut characters = output.chars().peekable();
    while let Some(character) = characters.next() {
        if matches!(character, '\r' | '\n') {
            html.push_str("<br>");
            html.push(character);
            if let Some(paired) = characters.next_if(|c| matches!(c, '\r' | '\n') && *c != character) {
                html.push(paired);
            }
        } else {
            html.push(character);
        }
    }
    html
}
