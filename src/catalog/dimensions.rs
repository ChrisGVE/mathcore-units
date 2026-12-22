//! The dimensions that several catalog entries share, by the name of the quantity
//! they measure. A dimension that only one unit has is written in its entry.

use crate::BaseDim::{self, Amount, Angle, Current, Length, Luminosity, Mass, Temperature, Time};

/// Non-zero exponents in the order of `BaseDim`.
type Exponents = &'static [(BaseDim, i32)];

pub(super) const DIMENSIONLESS: Exponents = &[];

pub(super) const LENGTH: Exponents = &[(Length, 1)];
pub(super) const MASS: Exponents = &[(Mass, 1)];
pub(super) const TIME: Exponents = &[(Time, 1)];
pub(super) const CURRENT: Exponents = &[(Current, 1)];
pub(super) const TEMPERATURE: Exponents = &[(Temperature, 1)];
pub(super) const AMOUNT: Exponents = &[(Amount, 1)];
pub(super) const LUMINOSITY: Exponents = &[(Luminosity, 1)];
pub(super) const ANGLE: Exponents = &[(Angle, 1)];

pub(super) const AREA: Exponents = &[(Length, 2)];
pub(super) const VOLUME: Exponents = &[(Length, 3)];
pub(super) const RATE: Exponents = &[(Time, -1)];
pub(super) const SPEED: Exponents = &[(Length, 1), (Time, -1)];
pub(super) const FORCE: Exponents = &[(Length, 1), (Mass, 1), (Time, -2)];
pub(super) const PRESSURE: Exponents = &[(Length, -1), (Mass, 1), (Time, -2)];
pub(super) const ENERGY: Exponents = &[(Length, 2), (Mass, 1), (Time, -2)];
pub(super) const POWER: Exponents = &[(Length, 2), (Mass, 1), (Time, -3)];
pub(super) const RADIATION_DOSE: Exponents = &[(Length, 2), (Time, -2)];
pub(super) const CHARGE: Exponents = &[(Time, 1), (Current, 1)];
pub(super) const MAGNETIC_FLUX_DENSITY: Exponents = &[(Mass, 1), (Time, -2), (Current, -1)];
