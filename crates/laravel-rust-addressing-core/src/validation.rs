use crate::{
    Address, AddressField, AddressFormatHelper, AddressFormatRepository, CountryRepository, Error,
    FieldOverrides, SubdivisionRepository, php_empty, postal::matches_pattern,
};

/// Validation settings from `CommerceGuys\Addressing\Validator\Constraints\AddressFormatConstraint`.
#[derive(Clone, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub struct AddressValidationOptions {
    /// Field overrides from `CommerceGuys\Addressing\Validator\Constraints\AddressFormatConstraint::$fieldOverrides`.
    pub field_overrides: FieldOverrides,
    /// Postal-code switch from `CommerceGuys\Addressing\Validator\Constraints\AddressFormatConstraint::$validatePostalCode`.
    pub validate_postal_code: bool,
    /// Message from `CommerceGuys\Addressing\Validator\Constraints\AddressFormatConstraint::$blankMessage`.
    pub blank_message: String,
    /// Message from `CommerceGuys\Addressing\Validator\Constraints\AddressFormatConstraint::$notBlankMessage`.
    pub not_blank_message: String,
    /// Message from `CommerceGuys\Addressing\Validator\Constraints\AddressFormatConstraint::$invalidMessage`.
    pub invalid_message: String,
}

impl Default for AddressValidationOptions {
    fn default() -> Self {
        Self {
            field_overrides: FieldOverrides::default(),
            validate_postal_code: true,
            blank_message: "This value should be blank".into(),
            not_blank_message: "This value should not be blank".into(),
            invalid_message: "This value is invalid.".into(),
        }
    }
}

/// A violation from `CommerceGuys\Addressing\Validator\Constraints\AddressFormatConstraintValidator::validate`.
#[derive(Clone, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum AddressViolation {
    /// A field violation from `CommerceGuys\Addressing\Validator\Constraints\AddressFormatConstraintValidator::addViolation`.
    Field {
        /// Field passed to `CommerceGuys\Addressing\Validator\Constraints\AddressFormatConstraintValidator::addViolation`.
        field: AddressField,
        /// Message passed to `CommerceGuys\Addressing\Validator\Constraints\AddressFormatConstraintValidator::addViolation`.
        message: String,
    },
    /// A repository error while running `CommerceGuys\Addressing\Validator\Constraints\AddressFormatConstraintValidator::validate`.
    Repository(Error),
}

impl AddressViolation {
    /// Gets the field passed to `CommerceGuys\Addressing\Validator\Constraints\AddressFormatConstraintValidator::addViolation`, if any.
    pub fn field(&self) -> Option<AddressField> {
        match self {
            Self::Field { field, .. } => Some(*field),
            Self::Repository(_) => None,
        }
    }

    /// Gets the message from `CommerceGuys\Addressing\Validator\Constraints\AddressFormatConstraintValidator::addViolation`, if any.
    pub fn message(&self) -> Option<&str> {
        match self {
            Self::Field { message, .. } => Some(message),
            Self::Repository(_) => None,
        }
    }
}

/// Checks an exact CLDR code as in `CommerceGuys\Addressing\Validator\Constraints\CountryConstraintValidator::validate`.
///
/// An empty code passes. The check is case-sensitive.
pub fn validate_country(repository: &CountryRepository, code: &str) -> bool {
    code.is_empty() || (code.len() == 2 && repository.contains(code).is_ok_and(|known| known))
}

/// Checks required and unused fields, subdivisions and postal codes as in
/// `CommerceGuys\Addressing\Validator\Constraints\AddressFormatConstraintValidator::validate`.
///
/// ```
/// use laravel_rust_addressing_core::{Address, AddressFormatRepository, AddressValidationOptions, SubdivisionRepository, validate_address};
/// let address = Address::default().with_country_code("BE");
/// let violations = validate_address(&AddressFormatRepository::new(), &SubdivisionRepository::new(), &address, &AddressValidationOptions::default());
/// assert_eq!(violations.len(), 5);
/// ```
pub fn validate_address(
    formats: &AddressFormatRepository,
    subdivisions: &SubdivisionRepository,
    address: &Address,
    options: &AddressValidationOptions,
) -> Vec<AddressViolation> {
    let mut violations = Vec::new();
    if let Err(error) = collect_violations(formats, subdivisions, address, options, &mut violations) {
        violations.push(AddressViolation::Repository(error));
    }
    violations
}

fn collect_violations(
    formats: &AddressFormatRepository,
    subdivisions: &SubdivisionRepository,
    address: &Address,
    options: &AddressValidationOptions,
    violations: &mut Vec<AddressViolation>,
) -> Result<(), Error> {
    if address.country_code().is_empty() {
        return Ok(());
    }

    let format = formats.get(address.country_code())?;
    let overrides = &options.field_overrides;
    let used = |field: &AddressField| {
        format.used_fields().contains(field) && !overrides.hidden_fields().contains(field)
    };
    let mut add = |field, message: &str| {
        violations.push(AddressViolation::Field {
            field,
            message: message.to_owned(),
        })
    };
    for field in AddressFormatHelper::required_fields(&format, overrides) {
        if php_empty(address.value(field)) {
            add(field, &options.not_blank_message);
        }
    }
    for &field in AddressField::ALL {
        if !used(&field) && !php_empty(address.value(field)) {
            add(field, &options.blank_message);
        }
    }

    let mut parents = vec![format.country_code()];
    let mut subdivision_pattern = None;
    for &field in format.subdivision_data_fields() {
        let value = address.value(field);
        if php_empty(value) || overrides.hidden_fields().contains(&field) {
            break;
        }
        let Some(subdivision) = subdivisions.get(value, &parents)? else {
            add(field, &options.invalid_message);
            break;
        };
        // The first ancestor with a pattern wins.
        subdivision_pattern = subdivision_pattern.or_else(|| {
            subdivision
                .postal_code_pattern()
                .filter(|pattern| !php_empty(pattern))
                .map(str::to_owned)
        });
        if !subdivision.has_children() {
            break;
        }
        parents.push(value);
    }

    let postal = address.postal_code();
    if options.validate_postal_code && used(&AddressField::PostalCode) && !php_empty(postal) {
        let pattern = subdivision_pattern
            .as_deref()
            .or_else(|| format.postal_code_pattern());
        if pattern.is_some_and(|pattern| !php_empty(pattern) && !matches_pattern(postal, pattern)) {
            add(AddressField::PostalCode, &options.invalid_message);
        }
    }
    Ok(())
}

/// Checks a postal code using the full-match semantics of
/// `CommerceGuys\Addressing\Validator\Constraints\AddressFormatConstraintValidator::validatePostalCode`.
///
/// Empty values pass for optional postal fields. If the administrative subdivision supplies
/// a postal pattern, it takes precedence over the country pattern.
pub fn validate_postal_code(
    country_code: &str,
    administrative_area: Option<&str>,
    postal_code: &str,
) -> Result<bool, Error> {
    let format = AddressFormatRepository::new().get(country_code)?;
    if postal_code.is_empty() && !format.required_fields().contains(&AddressField::PostalCode) {
        return Ok(true);
    }
    let subdivision = if let Some(area) = administrative_area.filter(|area| !php_empty(area))
        && format.subdivision_data_fields().first() == Some(&AddressField::AdministrativeArea)
    {
        SubdivisionRepository::new().get(area, &[format.country_code()])?
    } else {
        None
    };
    let pattern = subdivision
        .as_ref()
        .and_then(|item| item.postal_code_pattern())
        .filter(|pattern| !php_empty(pattern))
        .or_else(|| format.postal_code_pattern());
    Ok(pattern.is_none_or(|pattern| php_empty(pattern) || matches_pattern(postal_code, pattern)))
}
