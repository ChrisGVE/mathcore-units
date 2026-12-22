//! How a value in a unit converts to the canonical SI unit of its dimension.
//! The factors are `StaticScale`s, or a `ConstantId` where the factor is a
//! measured constant. Applying a conversion is left to the crates built on this
//! one.

use crate::{ConstantId, StaticScale, UnitId};

/// The conversion of a value `x_unit` in some unit to the value `x_si` in the
/// canonical SI unit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Conversion {
    /// x_si = scale · x_unit
    Linear {
        /// The size of the unit in the canonical SI unit.
        scale: StaticScale,
    },
    /// x_si = scale · x_unit + offset, as for the degrees Celsius and Fahrenheit.
    ///
    /// The offset applies only to a temperature standing alone. Inside a
    /// compound such as W/(m²·°C) the unit measures a temperature difference, and
    /// only `scale` applies.
    Affine {
        /// The size of one degree in the canonical SI unit.
        scale: StaticScale,
        /// The zero of the unit in the canonical SI unit.
        offset: StaticScale,
    },
    /// x_si = v · reference_scale · base^(x_unit / factor)
    ///
    /// Here v is the canonical SI value of the reference unit, or 1 when there is
    /// none, and x_si is the quantity that `quantity` names: for
    /// [`Power`](LogQuantity::Power) a power or a ratio of powers, for
    /// [`Amplitude`](LogQuantity::Amplitude) an amplitude (a pressure or a
    /// voltage) or a ratio of amplitudes.
    Logarithmic {
        /// What the logarithm is taken of.
        quantity: LogQuantity,
        /// The unit of the reference level; `None` for a plain ratio.
        reference: Option<UnitId>,
        /// The level of 0 on the logarithmic scale, in reference units.
        reference_scale: StaticScale,
        /// The base of the logarithm.
        base: LogBase,
        /// How many units make one factor of `base`: 10 for a decibel of power,
        /// 20 for a decibel of amplitude, 1 for a neper.
        factor: i32,
    },
    /// x_si = c · x_unit, where c is the value of a constant, as for the solar
    /// mass. The value itself is not part of this crate.
    FromConstant {
        /// The constant.
        id: ConstantId,
    },
}

/// What a logarithm is taken of.
///
/// A power goes with the square of an amplitude. One neper, an amplitude ratio of
/// e, is therefore a power ratio of e², or 20·log₁₀(e) ≈ 8.686 dB.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LogQuantity {
    /// A power, or a quantity proportional to one.
    Power,
    /// An amplitude, such as a pressure or a voltage.
    Amplitude,
}

/// The base of a logarithm.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum LogBase {
    /// Base 10, used by the decibels.
    Ten,
    /// Base e, used by the neper.
    E,
    /// Base 2. Reserved: no unit uses it.
    Two,
}
