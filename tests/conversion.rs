//! `Conversion`: its four forms are constant data, and equality compares the
//! numbers in them by value.

use mathcore_units::{ConstantId, Conversion, LogBase, LogQuantity, StaticScale, UnitId};

const ONE: StaticScale = StaticScale::new(1, 1, 0, 0);

/// A level in decibels relative to one watt, of the given quantity and factor.
const fn decibel(quantity: LogQuantity, factor: i32) -> Conversion {
    Conversion::Logarithmic {
        quantity,
        reference: Some(UnitId::Watt),
        reference_scale: ONE,
        base: LogBase::Ten,
        factor,
    }
}

#[test]
fn every_form_can_be_kept_in_a_static_table() {
    static TABLE: [Conversion; 4] = [
        Conversion::Linear { scale: ONE },
        Conversion::Affine {
            scale: ONE,
            offset: StaticScale::new(27_315, 100, 0, 0),
        },
        decibel(LogQuantity::Power, 10),
        Conversion::FromConstant {
            id: ConstantId::SolarMass,
        },
    ];

    let Conversion::Affine { offset, .. } = TABLE[1] else {
        panic!("the second entry is affine");
    };
    assert_eq!(
        (offset.num(), offset.den(), offset.exp10()),
        (27_315, 1, -2)
    );
}

#[test]
fn conversions_with_the_same_numbers_written_differently_are_equal() {
    assert_eq!(
        Conversion::Linear {
            scale: StaticScale::new(1, 1000, 0, 0)
        },
        Conversion::Linear {
            scale: StaticScale::new(1, 1, -3, 0)
        }
    );
}

#[test]
fn a_level_of_power_differs_from_a_level_of_amplitude() {
    assert_ne!(
        decibel(LogQuantity::Power, 10),
        decibel(LogQuantity::Amplitude, 10)
    );
}
