//! Physical dimensions: the eight base dimensions and `Dimension`, the map from
//! base dimension to exponent that describes what a unit measures.

use alloc::collections::BTreeMap;

enum_with_all! {
    /// A base dimension: the seven of the SI, plus plane angle.
    ///
    /// Plane angle is dimensionless in the strict SI. It is a base dimension
    /// here so that the argument of a sine can be told apart from a plain
    /// number. Solid angle is not one; the steradian is dimensionless.
    ///
    /// The enum is closed: a `match` on it needs no wildcard arm.
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
    #[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
    pub enum BaseDim {
        /// Length, in metres.
        Length,
        /// Mass, in kilograms.
        Mass,
        /// Time, in seconds.
        Time,
        /// Electric current, in amperes.
        Current,
        /// Thermodynamic temperature, in kelvins.
        Temperature,
        /// Amount of substance, in moles.
        Amount,
        /// Luminous intensity, in candelas.
        Luminosity,
        /// Plane angle, in radians.
        Angle,
    }
}

/// The dimension of a unit or quantity: an integer exponent per base dimension.
///
/// Exponents of zero are never stored, so two dimensions are equal exactly when
/// their non-zero exponents are. The default value is dimensionless.
///
/// With the `serde` feature it is an object of the non-zero exponents, such as
/// `{"Length": 1, "Time": -2}`. Reading drops zeros and rejects a repeated base.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize), serde(transparent))]
pub struct Dimension(BTreeMap<BaseDim, i32>);

impl Dimension {
    /// Builds a dimension from exponents given in any order. Repeated bases are
    /// added up.
    ///
    /// # Panics
    ///
    /// Panics if the sum for a base does not fit in an `i32`. Only the final sum
    /// counts, not the partial ones.
    pub fn from_exponents(e: impl IntoIterator<Item = (BaseDim, i32)>) -> Self {
        // In `i128` no iterator is long enough to overflow a partial sum.
        let mut sums: BTreeMap<BaseDim, i128> = BTreeMap::new();
        for (base, exponent) in e {
            *sums.entry(base).or_insert(0) += i128::from(exponent);
        }
        Self::from_distinct(sums.into_iter().map(|(base, sum)| {
            let exponent = i32::try_from(sum)
                .unwrap_or_else(|_| panic!("exponent {sum} of {base:?} does not fit in an i32"));
            (base, exponent)
        }))
    }

    /// The exponent of `base`, 0 when the dimension does not contain it.
    pub fn exponent(&self, base: BaseDim) -> i32 {
        self.0.get(&base).copied().unwrap_or(0)
    }

    /// The non-zero exponents, in the order of [`BaseDim`].
    pub fn iter(&self) -> impl Iterator<Item = (BaseDim, i32)> + '_ {
        self.0.iter().map(|(&base, &exponent)| (base, exponent))
    }

    /// Whether every exponent is zero.
    pub fn is_dimensionless(&self) -> bool {
        self.0.is_empty()
    }

    /// Stores exponents whose bases are all different, leaving out the zeros.
    fn from_distinct(exponents: impl IntoIterator<Item = (BaseDim, i32)>) -> Self {
        Self(
            exponents
                .into_iter()
                .filter(|&(_, exponent)| exponent != 0)
                .collect(),
        )
    }
}

/// Reading a `Dimension`. A derived implementation would keep zeros and let the
/// last of two repeated bases win.
#[cfg(feature = "serde")]
mod reading {
    use super::{BTreeMap, BaseDim, Dimension};
    use core::fmt;
    use serde::de::{Deserialize, Deserializer, Error, MapAccess, Visitor};

    impl<'de> Deserialize<'de> for Dimension {
        fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
            deserializer.deserialize_map(DimensionVisitor)
        }
    }

    struct DimensionVisitor;

    impl<'de> Visitor<'de> for DimensionVisitor {
        type Value = Dimension;

        fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
            formatter.write_str("an object of integer exponents by base dimension")
        }

        fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Dimension, A::Error> {
            // Zeros are kept until the end: a base is repeated even if one of its
            // exponents is zero.
            let mut exponents = BTreeMap::new();
            while let Some((base, exponent)) = map.next_entry::<BaseDim, i32>()? {
                if exponents.insert(base, exponent).is_some() {
                    return Err(A::Error::custom(format_args!(
                        "repeated dimension `{base:?}`"
                    )));
                }
            }
            Ok(Dimension::from_distinct(exponents))
        }
    }
}
