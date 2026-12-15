use crate::{Error, Locale, data};
use serde::Deserialize;
use std::{collections::BTreeMap, sync::OnceLock};

type SubdivisionData = BTreeMap<String, Group>;
type UpdateMap = BTreeMap<String, BTreeMap<String, String>>;

#[derive(Debug, Deserialize, Eq, PartialEq)]
struct Group {
    country_code: String,
    parents: Vec<String>,
    locale: Option<String>,
    subdivisions: Vec<Definition>,
}

#[derive(Debug, Deserialize, Eq, PartialEq)]
struct Definition {
    id: String,
    name: Option<String>,
    local_name: Option<String>,
    code: Option<String>,
    local_code: Option<String>,
    postal_code_pattern: Option<String>,
    #[serde(default)]
    has_children: bool,
}

fn definitions() -> Result<&'static SubdivisionData, Error> {
    static DATA: OnceLock<Result<SubdivisionData, Error>> = OnceLock::new();
    data(
        &DATA,
        "subdivisions",
        include_bytes!("../data/subdivisions.json.gz"),
    )
}

/// Subdivision from `CommerceGuys\Addressing\Subdivision\Subdivision`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Subdivision {
    group: &'static Group,
    definition: &'static Definition,
}

impl Subdivision {
    /// Returns the code from `CommerceGuys\Addressing\Subdivision\Subdivision::getCountryCode`.
    pub fn country_code(&self) -> &str {
        &self.group.country_code
    }

    /// Returns the ID of `CommerceGuys\Addressing\Subdivision\Subdivision::getParent`, when present.
    pub fn parent_id(&self) -> Option<&str> {
        self.group.parents.get(1..)?.last().map(String::as_str)
    }

    /// Gets the parent as in `CommerceGuys\Addressing\Subdivision\Subdivision::getParent`.
    pub fn parent(&self) -> Result<Option<Self>, Error> {
        let Some((id, parents)) = self.group.parents.split_last() else {
            return Ok(None);
        };
        if parents.is_empty() {
            return Ok(None);
        }
        let parents: Vec<_> = parents.iter().map(String::as_str).collect();
        SubdivisionRepository::new().get(id, &parents)
    }

    /// Returns the identifier from `CommerceGuys\Addressing\Subdivision\Subdivision::getId`.
    pub fn id(&self) -> &str {
        &self.definition.id
    }

    /// Returns the name from `CommerceGuys\Addressing\Subdivision\Subdivision::getName`.
    pub fn name(&self) -> &str {
        self.definition.name.as_deref().unwrap_or(self.id())
    }

    /// Returns the name from `CommerceGuys\Addressing\Subdivision\Subdivision::getLocalName`.
    pub fn local_name(&self) -> Option<&str> {
        self.definition
            .local_name
            .as_deref()
            .or_else(|| self.locale().map(|_| self.name()))
    }

    /// Returns the code from `CommerceGuys\Addressing\Subdivision\Subdivision::getCode`.
    pub fn code(&self) -> &str {
        self.definition.code.as_deref().unwrap_or(self.name())
    }

    /// Returns the code from `CommerceGuys\Addressing\Subdivision\Subdivision::getLocalCode`.
    pub fn local_code(&self) -> Option<&str> {
        self.definition
            .local_code
            .as_deref()
            .or_else(|| self.local_name())
    }

    /// Returns the pattern from `CommerceGuys\Addressing\Subdivision\Subdivision::getPostalCodePattern`.
    pub fn postal_code_pattern(&self) -> Option<&str> {
        self.definition.postal_code_pattern.as_deref()
    }

    /// Returns the locale from `CommerceGuys\Addressing\Subdivision\Subdivision::getLocale`.
    pub fn locale(&self) -> Option<&str> {
        self.group.locale.as_deref()
    }

    /// Checks for predefined children as in `CommerceGuys\Addressing\Subdivision\Subdivision::hasChildren`.
    pub fn has_children(&self) -> bool {
        self.definition.has_children
    }

    /// Loads the children as in `CommerceGuys\Addressing\Subdivision\Subdivision::getChildren`.
    pub fn children(&self) -> Result<Vec<Self>, Error> {
        if !self.has_children() {
            return Ok(Vec::new());
        }
        let mut parents: Vec<_> = self.group.parents.iter().map(String::as_str).collect();
        parents.push(self.id());
        SubdivisionRepository::new().get_all(&parents)
    }
}

/// Hierarchical lookup from `CommerceGuys\Addressing\Subdivision\SubdivisionRepository`.
///
/// ```
/// use laravel_rust_addressing_core::SubdivisionRepository;
/// let subdivisions = SubdivisionRepository::new();
/// assert_eq!(subdivisions.get("CA", &["US"])?.as_ref().map(|item| item.name()), Some("California"));
/// # Ok::<(), laravel_rust_addressing_core::Error>(())
/// ```
#[derive(Clone, Copy, Debug, Default)]
pub struct SubdivisionRepository {
    _private: (),
}

impl SubdivisionRepository {
    /// Creates a repository as in `CommerceGuys\Addressing\Subdivision\SubdivisionRepository::__construct`.
    pub const fn new() -> Self {
        Self { _private: () }
    }

    /// Finds an ID under the supplied country and ancestors as in `CommerceGuys\Addressing\Subdivision\SubdivisionRepository::get`.
    pub fn get(&self, id: &str, parents: &[&str]) -> Result<Option<Subdivision>, Error> {
        Ok(group(parents)?.and_then(|group| {
            group
                .subdivisions
                .iter()
                .find(|item| item.id == id)
                .map(|definition| Subdivision { group, definition })
        }))
    }

    /// Lists subdivisions in source order as in `CommerceGuys\Addressing\Subdivision\SubdivisionRepository::getAll`.
    pub fn get_all(&self, parents: &[&str]) -> Result<Vec<Subdivision>, Error> {
        Ok(group(parents)?
            .into_iter()
            .flat_map(|group| {
                group
                    .subdivisions
                    .iter()
                    .map(|definition| Subdivision { group, definition })
            })
            .collect())
    }

    /// Lists IDs and names as in `CommerceGuys\Addressing\Subdivision\SubdivisionRepository::getList`.
    pub fn get_list(&self, parents: &[&str], locale: Option<&str>) -> Result<Vec<(String, String)>, Error> {
        let Some(group) = group(parents)? else {
            return Ok(Vec::new());
        };
        let local = Locale::match_candidates(locale, group.locale.as_deref());
        Ok(group
            .subdivisions
            .iter()
            .map(|definition| {
                let subdivision = Subdivision { group, definition };
                let name = if local {
                    subdivision.local_name().unwrap_or(subdivision.name())
                } else {
                    subdivision.name()
                };
                (subdivision.id().to_owned(), name.to_owned())
            })
            .collect())
    }
}

fn group(parents: &[&str]) -> Result<Option<&'static Group>, Error> {
    if parents.is_empty() {
        return Err(Error::EmptyParents);
    }
    Ok(definitions()?
        .get(&parents.join("|"))
        .filter(|group| group.parents == parents))
}

/// Updates legacy IDs using `CommerceGuys\Addressing\Subdivision\SubdivisionUpdater`.
pub struct SubdivisionUpdater;

impl SubdivisionUpdater {
    /// Replaces a legacy value as in `CommerceGuys\Addressing\Subdivision\SubdivisionUpdater::updateValue`.
    pub fn update_value<'a>(country_code: &str, value: &'a str) -> Result<&'a str, Error> {
        if value.len() < 2 {
            return Ok(value);
        }
        Ok(Self::update_map()?
            .get(country_code)
            .and_then(|map| map.get(value))
            .map_or(value, String::as_str))
    }

    /// Gets the updates keyed by country as in `CommerceGuys\Addressing\Subdivision\SubdivisionUpdater::getUpdateMap`.
    pub fn update_map() -> Result<&'static UpdateMap, Error> {
        static DATA: OnceLock<Result<UpdateMap, Error>> = OnceLock::new();
        data(
            &DATA,
            "subdivision updates",
            include_bytes!("../data/subdivision_updates.json.gz"),
        )
    }
}
