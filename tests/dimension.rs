//! `BaseDim` and `Dimension`: normalisation of exponents, reading them back, and
//! the wire format behind the `serde` feature.

use mathcore_units::BaseDim::{Angle, Length, Mass, Time};
use mathcore_units::{BaseDim, Dimension};

#[test]
fn base_dimensions_are_the_seven_of_the_si_and_plane_angle() {
    assert_eq!(
        BaseDim::ALL,
        [
            BaseDim::Length,
            BaseDim::Mass,
            BaseDim::Time,
            BaseDim::Current,
            BaseDim::Temperature,
            BaseDim::Amount,
            BaseDim::Luminosity,
            BaseDim::Angle,
        ]
    );
}

#[test]
fn exponents_are_read_back_by_base() {
    let force = Dimension::from_exponents([(Mass, 1), (Length, 1), (Time, -2)]);
    assert_eq!(force.exponent(Mass), 1);
    assert_eq!(force.exponent(Length), 1);
    assert_eq!(force.exponent(Time), -2);
}

#[test]
fn an_absent_base_has_exponent_zero() {
    let length = Dimension::from_exponents([(Length, 1)]);
    assert_eq!(length.exponent(Angle), 0);
}

#[test]
fn iteration_follows_the_order_of_base_dimensions() {
    let force = Dimension::from_exponents([(Time, -2), (Mass, 1), (Length, 1)]);
    let exponents: Vec<_> = force.iter().collect();
    assert_eq!(exponents, [(Length, 1), (Mass, 1), (Time, -2)]);
}

#[test]
fn the_order_of_the_input_does_not_matter() {
    assert_eq!(
        Dimension::from_exponents([(Length, 1), (Time, -1)]),
        Dimension::from_exponents([(Time, -1), (Length, 1)])
    );
}

#[test]
fn different_exponents_make_different_dimensions() {
    assert_ne!(
        Dimension::from_exponents([(Length, 2)]),
        Dimension::from_exponents([(Length, 3)])
    );
}

#[test]
fn repeated_bases_are_added_up() {
    let area = Dimension::from_exponents([(Length, 3), (Length, -1)]);
    assert_eq!(area.iter().collect::<Vec<_>>(), [(Length, 2)]);
}

#[test]
fn a_zero_exponent_is_not_stored() {
    let time = Dimension::from_exponents([(Length, 0), (Time, 1)]);
    assert_eq!(time.iter().collect::<Vec<_>>(), [(Time, 1)]);
}

#[test]
fn a_base_whose_exponents_cancel_is_not_stored() {
    let ratio = Dimension::from_exponents([(Length, 1), (Length, -1)]);
    assert!(ratio.is_dimensionless());
    assert_eq!(ratio, Dimension::default());
}

#[test]
fn no_exponents_make_the_dimensionless_dimension() {
    let none = Dimension::from_exponents([]);
    assert!(none.is_dimensionless());
    assert_eq!(none.iter().count(), 0);
}

#[test]
fn a_dimension_with_an_exponent_is_not_dimensionless() {
    assert!(!Dimension::from_exponents([(Angle, 1)]).is_dimensionless());
}

#[test]
fn the_extreme_exponents_are_accepted() {
    let extreme = Dimension::from_exponents([(Length, i32::MAX), (Time, i32::MIN)]);
    assert_eq!(extreme.exponent(Length), 2_147_483_647);
    assert_eq!(extreme.exponent(Time), -2_147_483_648);
}

#[test]
fn a_partial_sum_outside_the_range_is_accepted() {
    let length = Dimension::from_exponents([(Length, i32::MAX), (Length, 1), (Length, -1)]);
    assert_eq!(length.exponent(Length), 2_147_483_647);
}

#[test]
#[should_panic(expected = "exponent 2147483648 of Length does not fit")]
fn a_sum_above_the_range_panics() {
    Dimension::from_exponents([(Length, i32::MAX), (Length, 1)]);
}

#[test]
#[should_panic(expected = "exponent -2147483649 of Time does not fit")]
fn a_sum_below_the_range_panics() {
    Dimension::from_exponents([(Time, i32::MIN), (Time, -1)]);
}

#[cfg(feature = "serde")]
mod wire {
    use super::*;

    fn read(json: &str) -> Result<Dimension, String> {
        serde_json::from_str(json).map_err(|error| error.to_string())
    }

    #[track_caller]
    fn assert_refused(json: &str, reason: &str) {
        let error = read(json).expect_err("the document must be refused");
        assert!(
            error.contains(reason),
            "expected `{reason}`, found `{error}`"
        );
    }

    #[test]
    fn a_dimension_is_written_as_an_object_of_exponents() {
        let acceleration = Dimension::from_exponents([(Time, -2), (Length, 1)]);
        assert_eq!(
            serde_json::to_string(&acceleration).unwrap(),
            r#"{"Length":1,"Time":-2}"#
        );
    }

    #[test]
    fn dimensionless_is_written_as_an_empty_object() {
        assert_eq!(serde_json::to_string(&Dimension::default()).unwrap(), "{}");
    }

    #[test]
    fn an_object_of_exponents_is_read() {
        assert_eq!(
            read(r#"{"Time": -2, "Length": 1}"#),
            Ok(Dimension::from_exponents([(Length, 1), (Time, -2)]))
        );
    }

    #[test]
    fn an_empty_object_is_read_as_dimensionless() {
        assert_eq!(read("{}"), Ok(Dimension::default()));
    }

    #[test]
    fn a_zero_exponent_is_dropped_on_reading() {
        assert_eq!(
            read(r#"{"Length": 1, "Mass": 0}"#),
            Ok(Dimension::from_exponents([(Length, 1)]))
        );
    }

    #[test]
    fn a_repeated_base_is_refused() {
        assert_refused(
            r#"{"Length": 1, "Length": 1}"#,
            "repeated dimension `Length`",
        );
    }

    #[test]
    fn a_base_repeated_after_a_zero_is_refused() {
        assert_refused(
            r#"{"Length": 0, "Length": 1}"#,
            "repeated dimension `Length`",
        );
    }

    #[test]
    fn an_unknown_base_is_refused() {
        assert_refused(r#"{"SolidAngle": 1}"#, "unknown variant `SolidAngle`");
    }

    #[test]
    fn an_exponent_outside_the_range_is_refused() {
        assert_refused(r#"{"Length": 2147483648}"#, "expected i32");
    }

    #[test]
    fn a_fractional_exponent_is_refused() {
        assert_refused(r#"{"Length": 0.5}"#, "expected i32");
    }

    #[test]
    fn an_array_is_refused() {
        assert_refused(
            r#"[["Length", 1]]"#,
            "expected an object of integer exponents",
        );
    }
}
