//! Catalog entries of the masses, radii and luminosities used as units, such as
//! the solar mass. The size of each is a constant whose value is kept in another
//! crate, so an entry only names the constant.

use super::dimensions::{LENGTH, MASS, POWER};
use super::unit_spec::UnitSpec;
use crate::{ConstantId, Conversion, PrefixPolicy, System, UnitId::*};

// In symbols and aliases the Sun is U+2299 or U+2609, the Earth U+2295, and the
// Moon U+263E or U+263D.

/// The conversion of a unit as large as a constant.
const fn constant(id: ConstantId) -> Conversion {
    Conversion::FromConstant { id }
}

pub(super) const UNITS: &[UnitSpec] = &[
    UnitSpec {
        id: SolarMass,
        dimension: MASS,
        system: System::SI,
        canonical_symbol: "M_sun",
        names: &["solar_mass", "solar_masses"],
        aliases: &["M_\u{2299}", "M_\u{2609}", "Msun"],
        conversion: constant(ConstantId::SolarMass),
        applies_prefix: PrefixPolicy::None,
        composition: &[],
    },
    UnitSpec {
        id: EarthMass,
        dimension: MASS,
        system: System::SI,
        canonical_symbol: "M_\u{2295}",
        names: &["earth_mass", "earth_masses"],
        aliases: &["M_earth"],
        conversion: constant(ConstantId::EarthMass),
        applies_prefix: PrefixPolicy::None,
        composition: &[],
    },
    UnitSpec {
        id: JupiterMass,
        dimension: MASS,
        system: System::SI,
        canonical_symbol: "M_J",
        names: &["jupiter_mass", "jupiter_masses"],
        aliases: &["M_jup"],
        conversion: constant(ConstantId::JupiterMass),
        applies_prefix: PrefixPolicy::None,
        composition: &[],
    },
    UnitSpec {
        id: LunarMass,
        dimension: MASS,
        system: System::SI,
        canonical_symbol: "M_\u{263E}",
        names: &["lunar_mass", "lunar_masses"],
        aliases: &["M_moon", "M_\u{263D}"],
        conversion: constant(ConstantId::LunarMass),
        applies_prefix: PrefixPolicy::None,
        composition: &[],
    },
    UnitSpec {
        id: ElectronMass,
        dimension: MASS,
        system: System::SI,
        canonical_symbol: "m_e",
        names: &["electron_mass", "electron_masses"],
        aliases: &[],
        conversion: constant(ConstantId::ElectronMass),
        applies_prefix: PrefixPolicy::None,
        composition: &[],
    },
    UnitSpec {
        id: ProtonMass,
        dimension: MASS,
        system: System::SI,
        canonical_symbol: "m_p",
        names: &["proton_mass", "proton_masses"],
        aliases: &[],
        conversion: constant(ConstantId::ProtonMass),
        applies_prefix: PrefixPolicy::None,
        composition: &[],
    },
    UnitSpec {
        id: NeutronMass,
        dimension: MASS,
        system: System::SI,
        canonical_symbol: "m_n",
        names: &["neutron_mass", "neutron_masses"],
        aliases: &[],
        conversion: constant(ConstantId::NeutronMass),
        applies_prefix: PrefixPolicy::None,
        composition: &[],
    },
    UnitSpec {
        id: SolarRadius,
        dimension: LENGTH,
        system: System::SI,
        canonical_symbol: "R_sun",
        names: &["solar_radius", "solar_radii"],
        aliases: &["R_\u{2299}", "R_\u{2609}", "Rsun"],
        conversion: constant(ConstantId::SolarRadius),
        applies_prefix: PrefixPolicy::None,
        composition: &[],
    },
    UnitSpec {
        id: EarthRadius,
        dimension: LENGTH,
        system: System::SI,
        canonical_symbol: "R_\u{2295}",
        names: &["earth_radius", "earth_radii"],
        aliases: &["R_earth"],
        conversion: constant(ConstantId::EarthRadius),
        applies_prefix: PrefixPolicy::None,
        composition: &[],
    },
    UnitSpec {
        id: SolarLuminosity,
        dimension: POWER,
        system: System::SI,
        canonical_symbol: "L_sun",
        names: &["solar_luminosity", "solar_luminosities"],
        aliases: &["L_\u{2299}", "L_\u{2609}", "Lsun"],
        conversion: constant(ConstantId::SolarLuminosity),
        applies_prefix: PrefixPolicy::None,
        composition: &[],
    },
    UnitSpec {
        id: AtomicMassUnit,
        dimension: MASS,
        system: System::SI,
        canonical_symbol: "u",
        names: &["dalton", "daltons", "atomic_mass_unit", "atomic_mass_units"],
        aliases: &["Da", "amu"],
        conversion: constant(ConstantId::AtomicMassUnit),
        applies_prefix: PrefixPolicy::SiDecimal,
        composition: &[],
    },
];
