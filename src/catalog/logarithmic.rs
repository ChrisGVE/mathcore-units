//! Catalog entries of the logarithmic units: the decibels and the neper. The
//! dimension of a level is that of the quantity it converts to.

use super::dimensions::{DIMENSIONLESS, POWER, PRESSURE};
use super::unit_spec::UnitSpec;
use crate::{Conversion, LogBase, LogQuantity, PrefixPolicy, StaticScale, System, UnitId::*};

pub(super) const UNITS: &[UnitSpec] = &[
    UnitSpec {
        id: Decibel,
        dimension: DIMENSIONLESS,
        system: System::None,
        canonical_symbol: "dB",
        names: &["decibel", "decibels"],
        aliases: &[],
        conversion: Conversion::Logarithmic {
            quantity: LogQuantity::Power,
            reference: None,
            reference_scale: StaticScale::new(1, 1, 0, 0),
            base: LogBase::Ten,
            factor: 10,
        },
        applies_prefix: PrefixPolicy::None,
        composition: &[],
    },
    UnitSpec {
        id: DecibelMilliwatt,
        dimension: POWER,
        system: System::SI,
        canonical_symbol: "dBm",
        names: &["decibel_milliwatt", "decibel_milliwatts"],
        aliases: &[],
        conversion: Conversion::Logarithmic {
            quantity: LogQuantity::Power,
            reference: Some(Watt),
            reference_scale: StaticScale::new(1, 1, -3, 0),
            base: LogBase::Ten,
            factor: 10,
        },
        applies_prefix: PrefixPolicy::None,
        composition: &[],
    },
    UnitSpec {
        id: DecibelWatt,
        dimension: POWER,
        system: System::SI,
        canonical_symbol: "dBW",
        names: &["decibel_watt", "decibel_watts"],
        aliases: &[],
        conversion: Conversion::Logarithmic {
            quantity: LogQuantity::Power,
            reference: Some(Watt),
            reference_scale: StaticScale::new(1, 1, 0, 0),
            base: LogBase::Ten,
            factor: 10,
        },
        applies_prefix: PrefixPolicy::None,
        composition: &[],
    },
    // Zero is a pressure of 20 μPa.
    UnitSpec {
        id: DecibelSpl,
        dimension: PRESSURE,
        system: System::SI,
        canonical_symbol: "dBSPL",
        names: &["decibel_spl", "decibels_spl"],
        aliases: &["dB_SPL"],
        conversion: Conversion::Logarithmic {
            quantity: LogQuantity::Amplitude,
            reference: Some(Pascal),
            reference_scale: StaticScale::new(20, 1, -6, 0),
            base: LogBase::Ten,
            factor: 20,
        },
        applies_prefix: PrefixPolicy::None,
        composition: &[],
    },
    UnitSpec {
        id: Neper,
        dimension: DIMENSIONLESS,
        system: System::None,
        canonical_symbol: "Np",
        names: &["neper", "nepers"],
        aliases: &[],
        conversion: Conversion::Logarithmic {
            quantity: LogQuantity::Amplitude,
            reference: None,
            reference_scale: StaticScale::new(1, 1, 0, 0),
            base: LogBase::E,
            factor: 1,
        },
        applies_prefix: PrefixPolicy::None,
        composition: &[],
    },
];
