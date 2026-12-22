//! Catalog entries of the units of one trade: the curie and the roentgen for
//! radiation, the carat for gemstones.

use super::dimensions::{MASS, RATE};
use super::{linear, unit_spec::UnitSpec};
use crate::BaseDim::{Current, Mass, Time};
use crate::{PrefixPolicy, System, UnitId::*};

pub(super) const UNITS: &[UnitSpec] = &[
    UnitSpec {
        id: Curie,
        dimension: RATE,
        system: System::SI,
        canonical_symbol: "Ci",
        names: &["curie", "curies"],
        aliases: &[],
        conversion: linear(37, 1, 9),
        applies_prefix: PrefixPolicy::SiDecimal,
        composition: &[],
    },
    UnitSpec {
        id: Roentgen,
        dimension: &[(Mass, -1), (Time, 1), (Current, 1)],
        system: System::SI,
        canonical_symbol: "R",
        names: &["roentgen", "roentgens"],
        aliases: &[],
        conversion: linear(258, 1, -6),
        applies_prefix: PrefixPolicy::SiDecimal,
        composition: &[(Coulomb, 1), (Kilogram, -1)],
    },
    UnitSpec {
        id: Carat,
        dimension: MASS,
        system: System::SI,
        canonical_symbol: "ct",
        names: &["carat", "carats"],
        aliases: &[],
        conversion: linear(2, 1, -4),
        applies_prefix: PrefixPolicy::None,
        composition: &[],
    },
];
