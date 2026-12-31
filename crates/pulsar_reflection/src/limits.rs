//! The limits a property is declared with (`#[property(min = .., max = ..)]`).
//!
//! They hold for what is written to a property from outside its class: by a
//! person in a panel, by a script, by a tool. [`clamp`](PropertyLimits::clamp)
//! is what those writers use, so all of them agree. A setter does not apply them
//! by itself, because a saved value has to come back as it was.

use std::any::{Any, TypeId};
use std::fmt;

/// The numbers a property takes, both ends included.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PropertyLimits {
    pub min: Option<f64>,
    pub max: Option<f64>,
    /// What one press of a panel's plus or minus button adds.
    pub step: Option<f64>,
}

/// A type that [`PropertyLimits`] can hold for.
pub trait LimitedNumber: Copy + PartialOrd + 'static {
    /// The nearest value of this type.
    fn from_limit(limit: f64) -> Self;
}

macro_rules! limited_numbers {
    ($($ty:ty),*) => {
        $(impl LimitedNumber for $ty {
            fn from_limit(limit: f64) -> Self {
                limit as Self
            }
        })*

        /// Run `$body` over each number in `value`, if its type has limits.
        fn each_number(value: &mut dyn Any, limits: &PropertyLimits) -> bool {
            $(
                if let Some(number) = value.downcast_mut::<$ty>() {
                    return limits.clamp_number(number);
                }
                if let Some(numbers) = value.downcast_mut::<[$ty; 2]>() {
                    return limits.clamp_numbers(numbers);
                }
                if let Some(numbers) = value.downcast_mut::<[$ty; 3]>() {
                    return limits.clamp_numbers(numbers);
                }
                if let Some(numbers) = value.downcast_mut::<[$ty; 4]>() {
                    return limits.clamp_numbers(numbers);
                }
            )*
            false
        }

        fn allows_each(value: &dyn Any, limits: &PropertyLimits) -> bool {
            $(
                if let Some(number) = value.downcast_ref::<$ty>() {
                    return limits.allows_number(*number);
                }
                if let Some(numbers) = value.downcast_ref::<[$ty; 2]>() {
                    return numbers.iter().all(|number| limits.allows_number(*number));
                }
                if let Some(numbers) = value.downcast_ref::<[$ty; 3]>() {
                    return numbers.iter().all(|number| limits.allows_number(*number));
                }
                if let Some(numbers) = value.downcast_ref::<[$ty; 4]>() {
                    return numbers.iter().all(|number| limits.allows_number(*number));
                }
            )*
            true
        }

        fn is_limited(ty: TypeId) -> bool {
            [$(
                TypeId::of::<$ty>(),
                TypeId::of::<[$ty; 2]>(),
                TypeId::of::<[$ty; 3]>(),
                TypeId::of::<[$ty; 4]>(),
            )*]
            .contains(&ty)
        }
    };
}

limited_numbers!(f32, f64, i32, i64, u32, u64);

impl PropertyLimits {
    /// Any number.
    pub const NONE: Self = Self {
        min: None,
        max: None,
        step: None,
    };

    /// Whether there is a number it refuses.
    pub fn is_limiting(&self) -> bool {
        self.min.is_some() || self.max.is_some()
    }

    /// Whether limits mean something for a property of this type: a number, or
    /// an array of two to four of them, each of which is limited.
    pub fn apply_to(ty: TypeId) -> bool {
        is_limited(ty)
    }

    /// Whether `value` is within the limits. "Not a number" is not; a value of a
    /// type without limits is.
    pub fn allows(&self, value: &dyn Any) -> bool {
        !self.is_limiting() || allows_each(value, self)
    }

    /// Bring `value` to the nearest one within the limits; `true` when that
    /// changed it.
    pub fn clamp(&self, value: &mut dyn Any) -> bool {
        self.is_limiting() && each_number(value, self)
    }

    /// [`allows`](Self::allows) for one number.
    pub fn allows_number<T: LimitedNumber>(&self, value: T) -> bool {
        // A limit is compared as the property's type has it: 0.1 is another
        // number in 32 bits than in 64.
        self.min.is_none_or(|min| value >= T::from_limit(min))
            && self.max.is_none_or(|max| value <= T::from_limit(max))
    }

    /// [`clamp`](Self::clamp) for one number.
    pub fn clamp_number<T: LimitedNumber>(&self, value: &mut T) -> bool {
        if self.allows_number(*value) {
            return false;
        }
        let nearest = match (self.min, self.max) {
            // Also of what is no number.
            (Some(min), Some(max)) if *value > T::from_limit(max) => max.max(min),
            (Some(min), _) => min,
            (None, Some(max)) => max,
            (None, None) => return false,
        };
        *value = T::from_limit(nearest);
        true
    }

    fn clamp_numbers<T: LimitedNumber>(&self, values: &mut [T]) -> bool {
        values
            .iter_mut()
            .fold(false, |changed, value| self.clamp_number(value) | changed)
    }
}

/// "from 0 to 10", "0 or more", "10 or less"; nothing without limits.
impl fmt::Display for PropertyLimits {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match (self.min, self.max) {
            (Some(min), Some(max)) => write!(f, "from {min} to {max}"),
            (Some(min), None) => write!(f, "{min} or more"),
            (None, Some(max)) => write!(f, "{max} or less"),
            (None, None) => Ok(()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn limits(min: Option<f64>, max: Option<f64>) -> PropertyLimits {
        PropertyLimits {
            min,
            max,
            step: None,
        }
    }

    fn clamped<T: Any + Copy>(limits: PropertyLimits, mut value: T) -> (T, bool) {
        let is_allowed = limits.allows(&value);
        let is_changed = limits.clamp(&mut value);
        assert_eq!(is_allowed, !is_changed);
        assert!(limits.allows(&value));
        (value, is_changed)
    }

    #[test]
    fn a_number_goes_to_the_nearest_end() {
        let both = limits(Some(-1.0), Some(2.0));
        assert_eq!(clamped(both, 5.0_f32), (2.0, true));
        assert_eq!(clamped(both, -5.0_f64), (-1.0, true));
        assert_eq!(clamped(both, 2_i32), (2, false));
        assert_eq!(clamped(both, i64::MIN), (-1, true));
        assert_eq!(clamped(both, u64::MAX), (2, true));
        assert_eq!(clamped(both, f32::NAN), (-1.0, true));
        assert_eq!(clamped(both, f32::INFINITY), (2.0, true));
        assert_eq!(clamped(limits(None, Some(2.0)), f64::NAN), (2.0, true));
        assert_eq!(clamped(limits(Some(0.0), None), 1e30_f32), (1e30, false));
        assert_eq!(
            clamped(both, [0.0_f32, 9.0, -9.0]),
            ([0.0, 2.0, -1.0], true)
        );
        assert_eq!(clamped(both, [0_u32, 9]), ([0, 2], true));
    }

    /// 0.1 has other digits in 32 bits, and is its own limit all the same.
    #[test]
    fn a_limit_is_within_itself() {
        let limits = limits(Some(0.1), Some(0.7));
        assert_eq!(clamped(limits, 0.1_f32), (0.1, false));
        assert_eq!(clamped(limits, 0.7_f32), (0.7, false));
        assert_eq!(clamped(limits, 0.1_f64), (0.1, false));
    }

    #[test]
    fn what_has_no_limits_is_left_alone() {
        assert_eq!(clamped(PropertyLimits::NONE, 1e9_f32), (1e9, false));
        assert_eq!(clamped(limits(Some(0.0), None), "text"), ("text", false));
        assert!(!PropertyLimits::apply_to(TypeId::of::<String>()));
        assert!(PropertyLimits::apply_to(TypeId::of::<[f32; 3]>()));
    }

    #[test]
    fn limits_say_what_they_are() {
        assert_eq!(limits(Some(0.0), Some(1.5)).to_string(), "from 0 to 1.5");
        assert_eq!(limits(Some(1.0), None).to_string(), "1 or more");
        assert_eq!(limits(None, Some(1.0)).to_string(), "1 or less");
    }
}
