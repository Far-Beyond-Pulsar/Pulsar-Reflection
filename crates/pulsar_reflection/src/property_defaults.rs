//! The default of each property of a class, one property at a time.
//!
//! `Default` answers for a whole value, so nothing can ask it what one field
//! goes back to, and a field cannot say that its default is another value or
//! that it has none. [`PropertyDefaults`] answers per property: an editor marks
//! the properties whose value differs from it and offers to put it back.
//!
//! `#[derive(EngineClass)]` implements it from the fields:
//!
//! | Field | Its default |
//! |---|---|
//! | `#[property]` | its value in the class's `Default` |
//! | `#[property(default = expr)]` | `expr` |
//! | `#[property(no_default)]` | none: an identity, a seed made for each instance |
//! | a property of a `#[sub_props]` group | what the group says; without a value of its own, its value in the *containing* class's `Default` |

use std::any::Any;

/// The default of each property of a class. Object safe: it is asked through
/// `dyn EngineClass`, whose supertrait it is.
pub trait PropertyDefaults {
    /// The default of property `property`, as the type its getter returns.
    /// `None`: the property has no default, or the class has no such property.
    ///
    /// Asked of a class's default instance (`EngineClass::create_default`,
    /// `EngineClassRegistry::create_instance`): a property that names no
    /// default of its own answers with its value in `self`.
    fn property_default(&self, property: &str) -> Option<Box<dyn Any>>;
}
