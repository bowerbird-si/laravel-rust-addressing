use crate::php_empty;
use regex::bytes::RegexBuilder;

/// Postal code rule matching from `CommerceGuys\Addressing\PostalCodeHelper`.
pub struct PostalCodeHelper;

impl PostalCodeHelper {
    /// Matches inclusion and exclusion rules as in `CommerceGuys\Addressing\PostalCodeHelper::match`.
    ///
    /// ```
    /// use laravel_rust_addressing_core::PostalCodeHelper;
    /// assert!(PostalCodeHelper::matches("1000", Some("1000:1299"), Some("1020")));
    /// ```
    pub fn matches(postal_code: &str, include_rule: Option<&str>, exclude_rule: Option<&str>) -> bool {
        include_rule
            .filter(|rule| !php_empty(rule))
            .is_none_or(|rule| matches_rule(postal_code, rule))
            && !exclude_rule
                .filter(|rule| !php_empty(rule))
                .is_some_and(|rule| matches_rule(postal_code, rule))
    }
}

fn matches_rule(postal_code: &str, rule: &str) -> bool {
    if let Some(expression) = rule.strip_prefix('/') {
        let Some((pattern, flags)) = split_regex(expression) else {
            return false;
        };
        let flags = flags.trim_end_matches([' ', '\r', '\n']);
        if flags.bytes().any(|flag| !b"imsxu".contains(&flag)) {
            return false;
        }
        let extended = flags.contains('x');
        let pattern = if extended {
            std::borrow::Cow::Owned(extended_pattern(pattern))
        } else {
            std::borrow::Cow::Borrowed(pattern)
        };
        return RegexBuilder::new(&pattern)
            .unicode(flags.contains('u'))
            .case_insensitive(flags.contains('i'))
            .multi_line(flags.contains('m'))
            .dot_matches_new_line(flags.contains('s'))
            .ignore_whitespace(extended)
            .build()
            .is_ok_and(|regex| regex.is_match(postal_code.as_bytes()));
    }

    let number = numeric(postal_code);
    rule.split(',')
        .map(|entry| entry.trim_matches([' ', '\t', '\r', '\n', '\x0B', '\0']))
        .any(|entry| {
            let mut parts = entry.split(':');
            let Some(first) = parts.next() else {
                return false;
            };
            if let Some(last) = parts.next() {
                if let (Some(start), Some(end), Some(value)) = (numeric(first), numeric(last), number) {
                    return in_range(value, start, end);
                }
                return false;
            }
            postal_code == entry
                || number
                    .zip(numeric(entry))
                    .is_some_and(|(left, right)| left.equals(right))
        })
}

// PHP ends a forward-slash-delimited pattern at the first unescaped slash.
fn split_regex(expression: &str) -> Option<(&str, &str)> {
    let mut escaped = false;
    for (index, byte) in expression.bytes().enumerate() {
        if escaped {
            escaped = false;
        } else if byte == b'\\' {
            escaped = true;
        } else if byte == b'/' {
            return Some((&expression[..index], &expression[index + 1..]));
        }
    }
    None
}

// Rust's extended mode also ignores whitespace inside a character class.
fn extended_pattern(pattern: &str) -> String {
    use std::fmt::Write as _;

    let mut output = String::new();
    let mut escaped = false;
    let mut in_class = false;
    let mut in_comment = false;
    for character in pattern.chars() {
        if in_comment {
            output.push(character);
            in_comment = character != '\n';
        } else if escaped {
            output.push(character);
            escaped = false;
        } else {
            match character {
                '\\' => escaped = true,
                '[' => in_class = true,
                ']' => in_class = false,
                '#' if !in_class => in_comment = true,
                character if in_class && (character.is_whitespace() || character == '#') => {
                    let _ = write!(output, r"\x{{{:x}}}", u32::from(character));
                    continue;
                }
                _ => (),
            }
            output.push(character);
        }
    }
    output
}

// PHP compares numeric strings numerically, and uses an integer range when both endpoints
// are integers. Retain the integers so large codes are not rounded through f64.
#[derive(Clone, Copy)]
enum Number {
    Int(i64),
    Float(f64),
}

impl Number {
    fn float(self) -> f64 {
        match self {
            Self::Int(value) => value as f64,
            Self::Float(value) => value,
        }
    }

    fn equals(self, other: Self) -> bool {
        match (self, other) {
            (Self::Int(a), Self::Int(b)) => a == b,
            _ => self.float() == other.float(),
        }
    }
}

fn numeric(value: &str) -> Option<Number> {
    let value = value.trim_ascii();
    if let Ok(value) = value.parse::<i64>() {
        return Some(Number::Int(value));
    }
    value
        .parse::<f64>()
        .ok()
        .filter(|value| value.is_finite())
        .map(Number::Float)
}

fn in_range(value: Number, start: Number, end: Number) -> bool {
    if let (Number::Int(value), Number::Int(start), Number::Int(end)) = (value, start, end) {
        return (start.min(end)..=start.max(end)).contains(&value);
    }
    let (value, start, end) = (value.float(), start.float(), end.float());
    let offset = if start <= end {
        value - start
    } else {
        start - value
    };
    let step = offset.round();
    offset >= 0.0
        && step <= (end - start).abs()
        && value == if start <= end { start + step } else { start - step }
}

pub(crate) fn matches_pattern(postal_code: &str, pattern: &str) -> bool {
    RegexBuilder::new(pattern)
        .unicode(false)
        .case_insensitive(true)
        .build()
        .ok()
        .and_then(|regex| regex.find(postal_code.as_bytes()))
        .is_some_and(|found| found.as_bytes() == postal_code.as_bytes())
}
