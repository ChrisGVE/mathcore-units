//! The catalog: one [`UnitSpec`] for every [`UnitId`], with the dimension,
//! symbol, names, prefix policy and exact conversion of the unit.
//!
//! ```
//! use mathcore_units::{catalog, Conversion, StaticScale, UnitId};
//!
//! let foot = catalog::lookup(UnitId::Foot);
//! assert_eq!(foot.canonical_symbol, "ft");
//! assert_eq!(
//!     foot.conversion,
//!     Conversion::Linear { scale: StaticScale::new(3048, 10_000, 0, 0) },
//! );
//! ```

// The entries are written in one file per group of units and joined here into a
// single table, in the order of `UnitId`.

mod constants_as_units;
mod dimensionless;
mod dimensions;
mod imperial;
mod logarithmic;
mod si_additional;
mod si_base;
mod si_derived;
mod si_legacy;
mod specialty;
pub(crate) mod unit_spec;

use crate::{Conversion, StaticScale, UnitId};
use unit_spec::UnitSpec;

/// The number of units.
const UNIT_COUNT: usize = UnitId::ALL.len();

/// The entry of each unit, at the position of its `UnitId`.
static CATALOG: [UnitSpec; UNIT_COUNT] = in_unit_id_order(&[
    si_base::UNITS,
    si_derived::UNITS,
    si_additional::UNITS,
    si_legacy::UNITS,
    imperial::UNITS,
    specialty::UNITS,
    logarithmic::UNITS,
    constants_as_units::UNITS,
    dimensionless::UNITS,
]);

/// The entries of all units, in the order of [`UnitId`].
pub fn all() -> &'static [UnitSpec] {
    &CATALOG
}

/// The entry of a unit. Every unit has one.
pub fn lookup(id: UnitId) -> &'static UnitSpec {
    &CATALOG[id as usize]
}

/// Joins the tables into one, with each entry at the position of its unit.
///
/// Panics if a unit has two entries or none. The catalog is a `static`, so there
/// the panic is a compile error.
const fn in_unit_id_order(tables: &[&[UnitSpec]]) -> [UnitSpec; UNIT_COUNT] {
    let mut found: [Option<UnitSpec>; UNIT_COUNT] = [None; UNIT_COUNT];
    let mut table = 0;
    while table < tables.len() {
        let mut row = 0;
        while row < tables[table].len() {
            let spec = tables[table][row];
            let position = spec.id as usize;
            assert!(
                found[position].is_none(),
                "a unit has more than one catalog entry"
            );
            found[position] = Some(spec);
            row += 1;
        }
        table += 1;
    }

    // An array needs a first value everywhere; the loop replaces every one.
    let mut joined = [tables[0][0]; UNIT_COUNT];
    let mut position = 0;
    while position < UNIT_COUNT {
        joined[position] = found[position].expect("a unit has no catalog entry");
        position += 1;
    }
    joined
}

/// The conversion x_si = (num / den) · 10^exp10 · x_unit.
const fn linear(num: i128, den: i128, exp10: i32) -> Conversion {
    Conversion::Linear {
        scale: StaticScale::new(num, den, exp10, 0),
    }
}
