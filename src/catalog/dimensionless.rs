//! Catalog entries of the units without a dimension: the steradian, the count and
//! the fractions such as percent. The logarithmic ratios are in `logarithmic.rs`.

use super::dimensions::DIMENSIONLESS;
use super::{linear, unit_spec::UnitSpec};
use crate::{PrefixPolicy, System, UnitId::*};

pub(super) const UNITS: &[UnitSpec] = &[
    UnitSpec {
        id: Steradian,
        dimension: DIMENSIONLESS,
        system: System::SI,
        canonical_symbol: "sr",
        names: &["steradian", "steradians"],
        aliases: &[],
        conversion: linear(1, 1, 0),
        applies_prefix: PrefixPolicy::SiDecimal,
        composition: &[],
    },
    UnitSpec {
        id: Count,
        dimension: DIMENSIONLESS,
        system: System::None,
        canonical_symbol: "count",
        names: &["count", "counts"],
        aliases: &[],
        conversion: linear(1, 1, 0),
        applies_prefix: PrefixPolicy::None,
        composition: &[],
    },
    UnitSpec {
        id: Percent,
        dimension: DIMENSIONLESS,
        system: System::None,
        canonical_symbol: "%",
        names: &["percent"],
        aliases: &[],
        conversion: linear(1, 1, -2),
        applies_prefix: PrefixPolicy::None,
        composition: &[],
    },
    // PER MILLE SIGN, U+2030.
    UnitSpec {
        id: PerMille,
        dimension: DIMENSIONLESS,
        system: System::None,
        canonical_symbol: "\u{2030}",
        names: &["permille", "per_mille"],
        aliases: &[],
        conversion: linear(1, 1, -3),
        applies_prefix: PrefixPolicy::None,
        composition: &[],
    },
    UnitSpec {
        id: PartsPerMillion,
        dimension: DIMENSIONLESS,
        system: System::None,
        canonical_symbol: "ppm",
        names: &["parts_per_million"],
        aliases: &[],
        conversion: linear(1, 1, -6),
        applies_prefix: PrefixPolicy::None,
        composition: &[],
    },
    UnitSpec {
        id: PartsPerBillion,
        dimension: DIMENSIONLESS,
        system: System::None,
        canonical_symbol: "ppb",
        names: &["parts_per_billion"],
        aliases: &[],
        conversion: linear(1, 1, -9),
        applies_prefix: PrefixPolicy::None,
        composition: &[],
    },
];
