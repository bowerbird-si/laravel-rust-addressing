use crate::{
    AddressField, AdministrativeAreaType, DependentLocalityType, Error, FieldOverrides, LocalityType,
    PostalCodeType, data, php_empty,
};
use serde::Deserialize;
use std::{collections::BTreeMap, sync::OnceLock};

type Definitions = BTreeMap<String, Definition>;

#[derive(Debug, Default, Deserialize)]
struct Definition {
    locale: Option<String>,
    format: Option<String>,
    local_format: Option<String>,
    #[serde(default)]
    default_values: BTreeMap<AddressField, String>,
    subdivision_data_fields: Option<Vec<AddressField>>,
    subdivision_depth: Option<usize>,
    required_fields: Option<Vec<AddressField>>,
    uppercase_fields: Option<Vec<AddressField>>,
    administrative_area_type: Option<AdministrativeAreaType>,
    locality_type: Option<LocalityType>,
    dependent_locality_type: Option<DependentLocalityType>,
    postal_code_type: Option<PostalCodeType>,
    postal_code_pattern: Option<String>,
    postal_code_prefix: Option<String>,
}

const GENERIC_FORMAT: &str =
    "%givenName %familyName\n%organization\n%addressLine1\n%addressLine2\n%addressLine3\n%locality";

/// Processed definition from `CommerceGuys\Addressing\AddressFormat\AddressFormat`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AddressFormat {
    country_code: String,
    locale: Option<String>,
    format: String,
    local_format: Option<String>,
    used_fields: Vec<AddressField>,
    used_subdivision_fields: Vec<AddressField>,
    subdivision_data_fields: Vec<AddressField>,
    subdivision_depth: usize,
    required_fields: Vec<AddressField>,
    uppercase_fields: Vec<AddressField>,
    default_values: BTreeMap<AddressField, String>,
    administrative_area_type: Option<AdministrativeAreaType>,
    locality_type: Option<LocalityType>,
    dependent_locality_type: Option<DependentLocalityType>,
    postal_code_type: Option<PostalCodeType>,
    postal_code_pattern: Option<String>,
    postal_code_prefix: Option<String>,
}

impl AddressFormat {
    fn from_definition(country_code: String, raw: &Definition) -> Result<Self, Error> {
        if php_empty(&country_code) {
            return Err(Error::MissingProperty("country_code"));
        }
        let format = raw.format.as_deref().unwrap_or(GENERIC_FORMAT);
        let used_fields: Vec<_> = AddressField::ALL
            .iter()
            .copied()
            .filter(|field| format.contains(&field.token()))
            .collect();
        let used_subdivision_fields: Vec<_> = AddressField::SUBDIVISIONS
            .into_iter()
            .filter(|field| used_fields.contains(field))
            .collect();
        let (subdivision_data_fields, subdivision_depth) = if let Some(fields) = &raw.subdivision_data_fields
        {
            let depth = fields
                .iter()
                .filter(|field| used_subdivision_fields.contains(field))
                .count();
            (fields.clone(), depth)
        } else {
            let depth = raw.subdivision_depth.unwrap_or_default();
            (
                AddressField::SUBDIVISIONS.into_iter().take(depth).collect(),
                depth,
            )
        };
        let mut required_fields = raw
            .required_fields
            .clone()
            .unwrap_or_else(|| vec![AddressField::AddressLine1, AddressField::Locality]);
        required_fields.extend([AddressField::GivenName, AddressField::FamilyName]);
        let uses_postal = used_fields.contains(&AddressField::PostalCode);
        Ok(Self {
            country_code,
            locale: raw.locale.clone(),
            format: format.to_owned(),
            local_format: raw.local_format.clone(),
            subdivision_data_fields,
            subdivision_depth,
            required_fields,
            uppercase_fields: raw
                .uppercase_fields
                .clone()
                .unwrap_or_else(|| vec![AddressField::Locality]),
            default_values: raw.default_values.clone(),
            administrative_area_type: used_fields
                .contains(&AddressField::AdministrativeArea)
                .then(|| raw.administrative_area_type.unwrap_or_default()),
            locality_type: used_fields
                .contains(&AddressField::Locality)
                .then(|| raw.locality_type.unwrap_or_default()),
            dependent_locality_type: used_fields
                .contains(&AddressField::DependentLocality)
                .then(|| raw.dependent_locality_type.unwrap_or_default()),
            postal_code_type: uses_postal.then(|| raw.postal_code_type.unwrap_or_default()),
            postal_code_pattern: raw.postal_code_pattern.clone().filter(|_| uses_postal),
            postal_code_prefix: raw.postal_code_prefix.clone().filter(|_| uses_postal),
            used_fields,
            used_subdivision_fields,
        })
    }

    /// Returns the value of `CommerceGuys\Addressing\AddressFormat\AddressFormat::getCountryCode`.
    pub fn country_code(&self) -> &str {
        &self.country_code
    }

    /// Returns the value of `CommerceGuys\Addressing\AddressFormat\AddressFormat::getLocale`.
    pub fn locale(&self) -> Option<&str> {
        self.locale.as_deref()
    }

    /// Returns the value of `CommerceGuys\Addressing\AddressFormat\AddressFormat::getFormat`.
    pub fn format(&self) -> &str {
        &self.format
    }

    /// Returns the value of `CommerceGuys\Addressing\AddressFormat\AddressFormat::getLocalFormat`.
    pub fn local_format(&self) -> Option<&str> {
        self.local_format.as_deref()
    }

    /// Returns the value of `CommerceGuys\Addressing\AddressFormat\AddressFormat::getUsedFields`.
    pub fn used_fields(&self) -> &[AddressField] {
        &self.used_fields
    }

    /// Returns the value of `CommerceGuys\Addressing\AddressFormat\AddressFormat::getUsedSubdivisionFields`.
    pub fn used_subdivision_fields(&self) -> &[AddressField] {
        &self.used_subdivision_fields
    }

    /// Returns the value of `CommerceGuys\Addressing\AddressFormat\AddressFormat::getSubdivisionDataFields`.
    pub fn subdivision_data_fields(&self) -> &[AddressField] {
        &self.subdivision_data_fields
    }

    /// Returns the value of `CommerceGuys\Addressing\AddressFormat\AddressFormat::getRequiredFields`.
    pub fn required_fields(&self) -> &[AddressField] {
        &self.required_fields
    }

    /// Returns the value of `CommerceGuys\Addressing\AddressFormat\AddressFormat::getUppercaseFields`.
    pub fn uppercase_fields(&self) -> &[AddressField] {
        &self.uppercase_fields
    }

    /// Returns the value of `CommerceGuys\Addressing\AddressFormat\AddressFormat::getSubdivisionDepth`.
    pub fn subdivision_depth(&self) -> usize {
        self.subdivision_depth
    }

    /// Returns the value of `CommerceGuys\Addressing\AddressFormat\AddressFormat::getDefaultValues`.
    pub fn default_values(&self) -> &BTreeMap<AddressField, String> {
        &self.default_values
    }

    /// Returns the value of `CommerceGuys\Addressing\AddressFormat\AddressFormat::getAdministrativeAreaType`.
    pub fn administrative_area_type(&self) -> Option<AdministrativeAreaType> {
        self.administrative_area_type
    }

    /// Returns the value of `CommerceGuys\Addressing\AddressFormat\AddressFormat::getLocalityType`.
    pub fn locality_type(&self) -> Option<LocalityType> {
        self.locality_type
    }

    /// Returns the value of `CommerceGuys\Addressing\AddressFormat\AddressFormat::getDependentLocalityType`.
    pub fn dependent_locality_type(&self) -> Option<DependentLocalityType> {
        self.dependent_locality_type
    }

    /// Returns the value of `CommerceGuys\Addressing\AddressFormat\AddressFormat::getPostalCodeType`.
    pub fn postal_code_type(&self) -> Option<PostalCodeType> {
        self.postal_code_type
    }

    /// Returns the value of `CommerceGuys\Addressing\AddressFormat\AddressFormat::getPostalCodePattern`.
    pub fn postal_code_pattern(&self) -> Option<&str> {
        self.postal_code_pattern.as_deref()
    }

    /// Returns the value of `CommerceGuys\Addressing\AddressFormat\AddressFormat::getPostalCodePrefix`.
    pub fn postal_code_prefix(&self) -> Option<&str> {
        self.postal_code_prefix.as_deref()
    }
}

/// Embedded definitions from `CommerceGuys\Addressing\AddressFormat\AddressFormatRepository`.
///
/// ```
/// use laravel_rust_addressing_core::AddressFormatRepository;
/// assert_eq!(AddressFormatRepository::new().get("be")?.country_code(), "BE");
/// # Ok::<(), laravel_rust_addressing_core::Error>(())
/// ```
#[derive(Clone, Copy, Debug, Default)]
pub struct AddressFormatRepository {
    _private: (),
}

impl AddressFormatRepository {
    /// Creates a repository as in `CommerceGuys\Addressing\AddressFormat\AddressFormatRepository::__construct`.
    pub const fn new() -> Self {
        Self { _private: () }
    }

    /// Gets a country format, using generic defaults when absent, as in `CommerceGuys\Addressing\AddressFormat\AddressFormatRepository::get`.
    pub fn get(&self, country_code: &str) -> Result<AddressFormat, Error> {
        let definitions = definitions()?;
        let country_code = country_code.to_ascii_uppercase();
        let generic = Definition::default();
        let definition = definitions.get(&country_code).unwrap_or(&generic);
        AddressFormat::from_definition(country_code, definition)
    }

    /// Gets the explicitly defined country formats as in `CommerceGuys\Addressing\AddressFormat\AddressFormatRepository::getAll`.
    pub fn get_all(&self) -> Result<BTreeMap<String, AddressFormat>, Error> {
        definitions()?
            .iter()
            .map(|(code, definition)| {
                Ok((
                    code.clone(),
                    AddressFormat::from_definition(code.clone(), definition)?,
                ))
            })
            .collect()
    }
}

fn definitions() -> Result<&'static Definitions, Error> {
    static DATA: OnceLock<Result<Definitions, Error>> = OnceLock::new();
    data(
        &DATA,
        "address formats",
        include_bytes!("../data/address_formats.json.gz"),
    )
}

/// Field layout helpers from `CommerceGuys\Addressing\AddressFormat\AddressFormatHelper`.
pub struct AddressFormatHelper;

impl AddressFormatHelper {
    /// Lists visible fields by line as in `CommerceGuys\Addressing\AddressFormat\AddressFormatHelper::getGroupedFields`.
    pub fn grouped_fields(format: &str, overrides: Option<&FieldOverrides>) -> Vec<Vec<AddressField>> {
        let hidden = overrides.map_or(&[][..], FieldOverrides::hidden_fields);
        format
            .split('\n')
            .filter_map(|line| {
                let fields: Vec<_> = line
                    .split('%')
                    .skip(1)
                    .filter_map(|part| {
                        AddressField::ALL
                            .iter()
                            .copied()
                            .find(|field| part.starts_with(field.as_str()))
                    })
                    .filter(|field| !hidden.contains(field))
                    .collect();
                (!fields.is_empty()).then_some(fields)
            })
            .collect()
    }

    /// Applies overrides as in `CommerceGuys\Addressing\AddressFormat\AddressFormatHelper::getRequiredFields`.
    pub fn required_fields(format: &AddressFormat, overrides: &FieldOverrides) -> Vec<AddressField> {
        let mut fields: Vec<_> = format
            .required_fields()
            .iter()
            .copied()
            .filter(|field| {
                !overrides.optional_fields().contains(field) && !overrides.hidden_fields().contains(field)
            })
            .collect();
        if !overrides.required_fields().is_empty() {
            let mut unique = Vec::new();
            for field in fields
                .into_iter()
                .chain(overrides.required_fields().iter().copied())
            {
                if !unique.contains(&field) {
                    unique.push(field);
                }
            }
            fields = unique;
        }
        fields
    }
}
