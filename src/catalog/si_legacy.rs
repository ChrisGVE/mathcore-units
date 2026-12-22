//! Catalog entries of the units of CGS origin that are still in use, counted as
//! SI units with a power of ten as factor.

use super::dimensions::{ENERGY, FORCE, MAGNETIC_FLUX_DENSITY, MASS};
use super::{linear, unit_spec::UnitSpec};
use crate::BaseDim::{Length, Mass, Time};
use crate::{PrefixPolicy, System, UnitId::*};

pub(super) const UNITS: &[UnitSpec] = &[
    UnitSpec {
        id: Gram,
        dimension: MASS,
        system: System::SI,
        canonical_symbol: "g",
        names: &["gram", "grams", "gramme", "grammes"],
        aliases: &[],
        conversion: linear(1, 1, -3),
        applies_prefix: PrefixPolicy::SiDecimal,
        composition: &[],
    },
    UnitSpec {
        id: Dyne,
        dimension: FORCE,
        system: System::SI,
        canonical_symbol: "dyn",
        names: &["dyne", "dynes"],
        aliases: &[],
        conversion: linear(1, 1, -5),
        applies_prefix: PrefixPolicy::SiDecimal,
        composition: &[(Gram, 1), (Meter, 1), (Second, -2)],
    },
    UnitSpec {
        id: Erg,
        dimension: ENERGY,
        system: System::SI,
        canonical_symbol: "erg",
        names: &["erg", "ergs"],
        aliases: &[],
        conversion: linear(1, 1, -7),
        applies_prefix: PrefixPolicy::SiDecimal,
        composition: &[(Dyne, 1), (Meter, 1)],
    },
    UnitSpec {
        id: Poise,
        dimension: &[(Length, -1), (Mass, 1), (Time, -1)],
        system: System::SI,
        canonical_symbol: "P",
        names: &["poise"],
        aliases: &[],
        conversion: linear(1, 1, -1),
        applies_prefix: PrefixPolicy::SiDecimal,
        composition: &[(Pascal, 1), (Second, 1)],
    },
    UnitSpec {
        id: Stokes,
        dimension: &[(Length, 2), (Time, -1)],
        system: System::SI,
        canonical_symbol: "St",
        names: &["stokes"],
        aliases: &[],
        conversion: linear(1, 1, -4),
        applies_prefix: PrefixPolicy::SiDecimal,
        composition: &[(Meter, 2), (Second, -1)],
    },
    UnitSpec {
        id: Gauss,
        dimension: MAGNETIC_FLUX_DENSITY,
        system: System::SI,
        canonical_symbol: "G",
        names: &["gauss"],
        aliases: &[],
        conversion: linear(1, 1, -4),
        applies_prefix: PrefixPolicy::SiDecimal,
        composition: &[],
    },
];
