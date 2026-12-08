//! Information classes V1 to V4 (SEC-01, SEC-05 to SEC-07,
//! `okf/architecture/zones.md`).
//!
//! Every typed entity implements [`Classified`] and so declares its class;
//! an `impl` without `CLASS` does not compile, a model without an `impl` is
//! found by `cargo xtask check-classes`. Definitions made at run time (for
//! example document types) use [`Definition`], whose class defaults to V2, so
//! nothing becomes public by omission.

use std::fmt;
use std::str::FromStr;

/// The class of a data element, from open (V1) to never processed (V4).
///
/// The order is the order of protection: `V1 < V2 < V3 < V4`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub enum InformationClass {
    /// Open data, may be shown without sign-in where a bundle offers it.
    V1,
    /// Intranet: signed-in users only. The default of every new definition.
    #[default]
    V2,
    /// Shielded: personnel and research data; only in zone V3.
    V3,
    /// Not processed by the platform at all.
    V4,
}

impl InformationClass {
    /// All classes, from open to never processed.
    pub const ALL: [Self; 4] = [Self::V1, Self::V2, Self::V3, Self::V4];

    /// The label used in definitions and the user interface: `"V1"` to `"V4"`.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::V1 => "V1",
            Self::V2 => "V2",
            Self::V3 => "V3",
            Self::V4 => "V4",
        }
    }
}

impl fmt::Display for InformationClass {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.label())
    }
}

/// A text that is not one of `V1`, `V2`, `V3`, `V4`.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("`{0}` is not an information class (V1, V2, V3 or V4)")]
pub struct UnknownClass(pub String);

impl FromStr for InformationClass {
    type Err = UnknownClass;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        Self::ALL
            .into_iter()
            .find(|class| class.label() == text)
            .ok_or_else(|| UnknownClass(text.to_owned()))
    }
}

/// The deployment a definition is loaded into (`okf/architecture/zones.md`):
/// zone N or zone V3. Displayed as `N` and `V3`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Zone {
    /// Zone N, the normal zone: classes V1 and V2.
    N,
    /// Zone V3, the shielded zone: classes V1 to V3.
    V3,
}

impl fmt::Display for Zone {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::N => "N",
            Self::V3 => "V3",
        })
    }
}

impl Zone {
    /// Whether data of `class` may live in this zone. V4 lives nowhere.
    #[must_use]
    pub const fn admits(self, class: InformationClass) -> bool {
        match class {
            InformationClass::V1 | InformationClass::V2 => true,
            InformationClass::V3 => matches!(self, Self::V3),
            InformationClass::V4 => false,
        }
    }
}

/// Why a definition is refused.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ClassError {
    /// A field is classed below its entity.
    #[error("field `{entity}.{field}` is {field_class}, below its entity's class {entity_class}")]
    FieldBelowEntity {
        /// The entity.
        entity: String,
        /// The field.
        field: String,
        /// The field's declared class.
        field_class: InformationClass,
        /// The entity's class.
        entity_class: InformationClass,
    },
    /// The class may not live in the zone; V4 is refused in every zone.
    #[error("`{element}` is {class}, which zone {zone} does not admit")]
    Refused {
        /// The entity, or `entity.field`.
        element: String,
        /// The declared class.
        class: InformationClass,
        /// The zone that refuses it.
        zone: Zone,
    },
    /// A field is declared twice.
    #[error("field `{entity}.{field}` is declared twice")]
    DuplicateField {
        /// The entity.
        entity: String,
        /// The field.
        field: String,
    },
}

/// A typed entity (a Rust model) and its information class.
///
/// `CLASS` has no default: an `impl` that leaves it out does not compile.
/// Fields not listed in `FIELDS` have the entity's class: `CLASS` declares them.
pub trait Classified {
    /// The class of the entity.
    const CLASS: InformationClass;
    /// Fields classed higher than the entity, with their class.
    const FIELDS: &'static [(&'static str, InformationClass)] = &[];
}

/// The classification of one entity: its class and the classes of its
/// fields. A field added without a class gets the entity's class, but at
/// least V2: V1 only where declared, so a new field never becomes public
/// by omission.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Definition {
    name: String,
    class: InformationClass,
    fields: Vec<(String, Option<InformationClass>)>,
}

impl Definition {
    /// A new definition of class V2, the default, so nothing becomes
    /// public by omission.
    #[must_use]
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            class: InformationClass::default(),
            fields: Vec::new(),
        }
    }

    /// The definition of a typed entity, named `name`.
    #[must_use]
    pub fn of<T: Classified>(name: impl Into<String>) -> Self {
        T::FIELDS
            .iter()
            .fold(Self::new(name).class(T::CLASS), |definition, (field, class)| {
                definition.classed_field(*field, *class)
            })
    }

    /// Declares the entity's class.
    #[must_use]
    pub const fn class(mut self, class: InformationClass) -> Self {
        self.class = class;
        self
    }

    /// Adds a field without its own class: the entity's class, at least V2.
    #[must_use]
    pub fn field(mut self, name: impl Into<String>) -> Self {
        self.fields.push((name.into(), None));
        self
    }

    /// Adds a field with its own class.
    #[must_use]
    pub fn classed_field(mut self, name: impl Into<String>, class: InformationClass) -> Self {
        self.fields.push((name.into(), Some(class)));
        self
    }

    /// The entity's name.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// The entity's declared class.
    #[must_use]
    pub const fn entity_class(&self) -> InformationClass {
        self.class
    }

    /// The class of field `name`, or `None` if the entity has no such field.
    #[must_use]
    pub fn field_class(&self, name: &str) -> Option<InformationClass> {
        self.fields
            .iter()
            .find(|(field, _)| field == name)
            .map(|(_, declared)| self.resolved(*declared))
    }

    /// A field's class: the declared one, else the entity's, at least V2.
    fn resolved(&self, declared: Option<InformationClass>) -> InformationClass {
        declared.unwrap_or_else(|| self.class.max(InformationClass::default()))
    }

    /// Checks the definition for `zone` and returns the effective class of
    /// a record: the highest of the entity's and its fields' classes.
    ///
    /// # Errors
    ///
    /// A field below the entity's class, a field declared twice, or a class
    /// the zone does not admit (V3 in zone N, V4 anywhere).
    pub fn check(&self, zone: Zone) -> Result<InformationClass, ClassError> {
        admit(&self.name, self.class, zone)?;
        let mut effective = self.class;
        for (index, (field, declared)) in self.fields.iter().enumerate() {
            if self.fields[..index].iter().any(|(earlier, _)| earlier == field) {
                return Err(ClassError::DuplicateField {
                    entity: self.name.clone(),
                    field: field.clone(),
                });
            }
            let class = self.resolved(*declared);
            if class < self.class {
                return Err(ClassError::FieldBelowEntity {
                    entity: self.name.clone(),
                    field: field.clone(),
                    field_class: class,
                    entity_class: self.class,
                });
            }
            admit(&format!("{}.{field}", self.name), class, zone)?;
            effective = effective.max(class);
        }
        Ok(effective)
    }
}

fn admit(element: &str, class: InformationClass, zone: Zone) -> Result<(), ClassError> {
    if zone.admits(class) {
        Ok(())
    } else {
        Err(ClassError::Refused {
            element: element.to_owned(),
            class,
            zone,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::{ClassError, Classified, Definition, InformationClass, UnknownClass, Zone};
    use InformationClass::{V1, V2, V3, V4};

    #[test]
    fn classes_are_ordered_by_protection() {
        assert!(V1 < V2 && V2 < V3 && V3 < V4);
        assert_eq!(InformationClass::ALL, [V1, V2, V3, V4]);
    }

    #[test]
    fn labels_round_trip_and_unknown_text_is_refused() {
        for class in InformationClass::ALL {
            assert_eq!(class.to_string().parse(), Ok(class));
        }
        assert_eq!(
            ["V1", "V2", "V3", "V4"],
            InformationClass::ALL.map(InformationClass::label)
        );
        assert_eq!("v2".parse::<InformationClass>(), Err(UnknownClass("v2".to_owned())));
        assert_eq!("".parse::<InformationClass>(), Err(UnknownClass(String::new())));
    }

    #[test]
    fn v2_is_the_default_of_a_new_definition() {
        assert_eq!(InformationClass::default(), V2);
        let definition = Definition::new("note").field("text");
        assert_eq!(definition.entity_class(), V2);
        assert_eq!(definition.field_class("text"), Some(V2));
        assert_eq!(definition.check(Zone::N), Ok(V2));
    }

    #[test]
    fn v1_only_where_declared() {
        let open = Definition::new("catalog_entry").class(V1).classed_field("title", V1);
        assert_eq!(open.check(Zone::N), Ok(V1));
        let undeclared = Definition::new("catalog_entry").class(V1).field("title");
        assert_eq!(undeclared.field_class("title"), Some(V2));
        assert_eq!(undeclared.check(Zone::N), Ok(V2));
    }

    #[test]
    fn a_field_without_class_has_its_entitys_class() {
        let definition = Definition::new("person").class(V3).field("name");
        assert_eq!(definition.field_class("name"), Some(V3));
        assert_eq!(definition.field_class("missing"), None);
        assert_eq!(definition.name(), "person");
    }

    #[test]
    fn a_field_below_its_entity_is_refused() {
        let definition = Definition::new("person").class(V3).classed_field("name", V2);
        assert_eq!(
            definition.check(Zone::V3),
            Err(ClassError::FieldBelowEntity {
                entity: "person".to_owned(),
                field: "name".to_owned(),
                field_class: V2,
                entity_class: V3,
            })
        );
    }

    #[test]
    fn a_field_equal_to_its_entity_is_accepted() {
        let definition = Definition::new("person").class(V3).classed_field("name", V3);
        assert_eq!(definition.check(Zone::V3), Ok(V3));
    }

    #[test]
    fn effective_class_is_the_highest_field() {
        let definition = Definition::new("ticket")
            .class(V1)
            .classed_field("title", V1)
            .classed_field("body", V3)
            .classed_field("tag", V2);
        assert_eq!(definition.check(Zone::V3), Ok(V3));
    }

    #[test]
    fn v4_is_refused_in_every_zone() {
        for zone in [Zone::N, Zone::V3] {
            assert!(!zone.admits(V4));
            assert_eq!(
                Definition::new("secret").class(V4).check(zone),
                Err(ClassError::Refused {
                    element: "secret".to_owned(),
                    class: V4,
                    zone
                })
            );
            assert_eq!(
                Definition::new("note").classed_field("secret", V4).check(zone),
                Err(ClassError::Refused {
                    element: "note.secret".to_owned(),
                    class: V4,
                    zone
                })
            );
        }
    }

    #[test]
    fn v3_lives_only_in_zone_v3() {
        assert!(Zone::V3.admits(V3) && !Zone::N.admits(V3));
        for class in [V1, V2] {
            assert!(Zone::N.admits(class) && Zone::V3.admits(class));
        }
        assert_eq!(Definition::new("person").class(V3).check(Zone::V3), Ok(V3));
        assert_eq!(
            Definition::new("note").classed_field("salary", V3).check(Zone::N),
            Err(ClassError::Refused {
                element: "note.salary".to_owned(),
                class: V3,
                zone: Zone::N
            })
        );
    }

    #[test]
    fn a_field_declared_twice_is_refused() {
        let definition = Definition::new("note").field("text").classed_field("text", V3);
        assert_eq!(
            definition.check(Zone::V3),
            Err(ClassError::DuplicateField {
                entity: "note".to_owned(),
                field: "text".to_owned(),
            })
        );
    }

    struct Room;
    impl Classified for Room {
        const CLASS: InformationClass = V1;
        const FIELDS: &'static [(&'static str, InformationClass)] = &[("booking_contact", V2)];
    }

    struct Plain;
    impl Classified for Plain {
        const CLASS: InformationClass = V2;
    }

    #[test]
    fn a_typed_entity_brings_its_declared_classes() {
        let room = Definition::of::<Room>("room");
        assert_eq!(room.entity_class(), V1);
        assert_eq!(room.field_class("booking_contact"), Some(V2));
        assert_eq!(room.check(Zone::N), Ok(V2));
        assert_eq!(Definition::of::<Plain>("plain").check(Zone::N), Ok(V2));
    }

    #[test]
    fn zones_display_as_in_the_documentation() {
        assert_eq!([Zone::N.to_string(), Zone::V3.to_string()], ["N", "V3"]);
    }

    #[test]
    fn errors_name_the_element() {
        let refused = Definition::new("x").class(V4).check(Zone::N);
        assert_eq!(
            refused.map_err(|error| error.to_string()),
            Err("`x` is V4, which zone N does not admit".to_owned())
        );
    }
}
