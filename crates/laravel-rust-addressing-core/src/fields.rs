use crate::Error;
use serde::{Deserialize, Serialize};
use std::str::FromStr;

macro_rules! php_enum {
    ($(#[$enum_attr:meta])* $name:ident, $php:literal, $( $(#[$variant_attr:meta])* $variant:ident => ($value:literal, $constant:literal) ),+ $(,)?) => {
        #[doc = concat!("Constants from `", $php, "`.")]
        #[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
        #[non_exhaustive]
        $(#[$enum_attr])*
        pub enum $name {
            $(
                #[doc = concat!("`", $php, "::", $constant, "` (`", $value, "`).")]
                #[serde(rename = $value)]
                $(#[$variant_attr])*
                $variant,
            )+
        }

        impl $name {
            #[doc = concat!("Lists the values from `", $php, "::getAll` in declaration order.")]
            pub const ALL: &'static [Self] = &[$(Self::$variant),+];

            #[doc = concat!("Returns the string value of a `", $php, "` constant.")]
            pub const fn as_str(self) -> &'static str {
                match self { $(Self::$variant => $value),+ }
            }
        }

        impl FromStr for $name {
            type Err = Error;

            fn from_str(value: &str) -> Result<Self, Self::Err> {
                match value {
                    $($value => Ok(Self::$variant),)+
                    _ => Err(Error::UnknownConstant(value.to_owned())),
                }
            }
        }
    };
}

php_enum! { AddressField, r"CommerceGuys\Addressing\AddressFormat\AddressField",
    AdministrativeArea => ("administrativeArea", "ADMINISTRATIVE_AREA"),
    Locality => ("locality", "LOCALITY"),
    DependentLocality => ("dependentLocality", "DEPENDENT_LOCALITY"),
    PostalCode => ("postalCode", "POSTAL_CODE"),
    SortingCode => ("sortingCode", "SORTING_CODE"),
    AddressLine1 => ("addressLine1", "ADDRESS_LINE1"),
    AddressLine2 => ("addressLine2", "ADDRESS_LINE2"),
    AddressLine3 => ("addressLine3", "ADDRESS_LINE3"),
    Organization => ("organization", "ORGANIZATION"),
    GivenName => ("givenName", "GIVEN_NAME"),
    AdditionalName => ("additionalName", "ADDITIONAL_NAME"),
    FamilyName => ("familyName", "FAMILY_NAME"),
}

php_enum! { FieldOverride, r"CommerceGuys\Addressing\AddressFormat\FieldOverride",
    Hidden => ("hidden", "HIDDEN"),
    Optional => ("optional", "OPTIONAL"),
    Required => ("required", "REQUIRED"),
}

php_enum! { #[derive(Default)] AdministrativeAreaType, r"CommerceGuys\Addressing\AddressFormat\AdministrativeAreaType",
    Area => ("area", "AREA"),
    Canton => ("canton", "CANTON"),
    County => ("county", "COUNTY"),
    Department => ("department", "DEPARTMENT"),
    District => ("district", "DISTRICT"),
    DoSi => ("do_si", "DO_SI"),
    Emirate => ("emirate", "EMIRATE"),
    Island => ("island", "ISLAND"),
    Parish => ("parish", "PARISH"),
    Prefecture => ("prefecture", "PREFECTURE"),
    #[default]
    Province => ("province", "PROVINCE"),
    Region => ("region", "REGION"),
    State => ("state", "STATE"),
}

php_enum! { #[derive(Default)] LocalityType, r"CommerceGuys\Addressing\AddressFormat\LocalityType",
    #[default]
    City => ("city", "CITY"),
    District => ("district", "DISTRICT"),
    PostTown => ("post_town", "POST_TOWN"),
    Suburb => ("suburb", "SUBURB"),
    TownCity => ("town_city", "TOWN_CITY"),
}

php_enum! { #[derive(Default)] DependentLocalityType, r"CommerceGuys\Addressing\AddressFormat\DependentLocalityType",
    District => ("district", "DISTRICT"),
    Neighborhood => ("neighborhood", "NEIGHBORHOOD"),
    VillageTownship => ("village_township", "VILLAGE_TOWNSHIP"),
    #[default]
    Suburb => ("suburb", "SUBURB"),
    Townland => ("townland", "TOWNLAND"),
}

php_enum! { #[derive(Default)] PostalCodeType, r"CommerceGuys\Addressing\AddressFormat\PostalCodeType",
    Eircode => ("eircode", "EIR"),
    Pin => ("pin", "PIN"),
    #[default]
    Postal => ("postal", "POSTAL"),
    Zip => ("zip", "ZIP"),
}

impl AddressField {
    /// Returns the placeholder from `CommerceGuys\Addressing\AddressFormat\AddressField::getTokens`.
    pub fn token(self) -> String {
        format!("%{}", self.as_str())
    }

    pub(crate) const fn css_class(self) -> &'static str {
        match self {
            Self::AdministrativeArea => "administrative-area",
            Self::Locality => "locality",
            Self::DependentLocality => "dependent-locality",
            Self::PostalCode => "postal-code",
            Self::SortingCode => "sorting-code",
            Self::AddressLine1 => "address-line1",
            Self::AddressLine2 => "address-line2",
            Self::AddressLine3 => "address-line3",
            Self::Organization => "organization",
            Self::GivenName => "given-name",
            Self::AdditionalName => "additional-name",
            Self::FamilyName => "family-name",
        }
    }

    pub(crate) const SUBDIVISIONS: [Self; 3] =
        [Self::AdministrativeArea, Self::Locality, Self::DependentLocality];
}

/// Ordered field overrides from `CommerceGuys\Addressing\AddressFormat\FieldOverrides`.
///
/// ```
/// use laravel_rust_addressing_core::{AddressField, FieldOverride, FieldOverrides};
/// let overrides = FieldOverrides::new([(AddressField::Organization, FieldOverride::Required)]);
/// assert_eq!(overrides.required_fields(), &[AddressField::Organization]);
/// ```
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct FieldOverrides {
    hidden: Vec<AddressField>,
    optional: Vec<AddressField>,
    required: Vec<AddressField>,
}

impl FieldOverrides {
    /// Assigns overrides as in `CommerceGuys\Addressing\AddressFormat\FieldOverrides::__construct`.
    pub fn new(definition: impl IntoIterator<Item = (AddressField, FieldOverride)>) -> Self {
        let mut entries = Vec::new();
        for (field, value) in definition {
            if let Some((_, previous)) = entries.iter_mut().find(|(key, _)| *key == field) {
                *previous = value;
            } else {
                entries.push((field, value));
            }
        }
        let mut overrides = Self::default();
        for (field, value) in entries {
            match value {
                FieldOverride::Hidden => overrides.hidden.push(field),
                FieldOverride::Optional => overrides.optional.push(field),
                FieldOverride::Required => overrides.required.push(field),
            }
        }
        overrides
    }

    /// Lists hidden fields as in `CommerceGuys\Addressing\AddressFormat\FieldOverrides::getHiddenFields`.
    pub fn hidden_fields(&self) -> &[AddressField] {
        &self.hidden
    }

    /// Lists optional fields as in `CommerceGuys\Addressing\AddressFormat\FieldOverrides::getOptionalFields`.
    pub fn optional_fields(&self) -> &[AddressField] {
        &self.optional
    }

    /// Lists required fields as in `CommerceGuys\Addressing\AddressFormat\FieldOverrides::getRequiredFields`.
    pub fn required_fields(&self) -> &[AddressField] {
        &self.required
    }
}
