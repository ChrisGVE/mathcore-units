//! `UnitExpression`: comparing trees, and the parts of the wire format behind the
//! `serde` feature that are declared on the type: optional fields and the refusal
//! of unknown or repeated ones.

use mathcore_units::UnitExpression::{self, Atom, Binary, Literal, Log, Unary};
use mathcore_units::{BinaryOp, LogOp, Scale, SiPrefix, UnaryOp, UnitId};

fn atom(id: UnitId) -> UnitExpression {
    Atom { id, prefix: None }
}

fn binary(op: BinaryOp, left: UnitExpression, right: UnitExpression) -> UnitExpression {
    Binary {
        op,
        left: Box::new(left),
        right: Box::new(right),
    }
}

fn number(text: &str) -> UnitExpression {
    Literal(Scale::new(text.parse().unwrap(), 0))
}

#[test]
fn trees_of_the_same_shape_and_leaves_are_equal() {
    let speed = || binary(BinaryOp::Div, atom(UnitId::Meter), atom(UnitId::Second));
    assert_eq!(speed(), speed());
}

#[test]
fn a_prefix_makes_a_different_expression() {
    let kilometer = Atom {
        id: UnitId::Meter,
        prefix: Some(SiPrefix::Kilo),
    };
    assert_ne!(kilometer, atom(UnitId::Meter));
}

#[test]
fn expressions_are_compared_by_structure_and_not_by_meaning() {
    let quotient = binary(BinaryOp::Div, number("1"), atom(UnitId::Second));
    let inverse = Unary {
        op: UnaryOp::Inv,
        child: Box::new(atom(UnitId::Second)),
    };
    assert_ne!(quotient, inverse);
}

#[test]
fn a_reference_makes_a_different_logarithm() {
    let logarithm = |reference| Log {
        op: LogOp::Log10,
        argument: Box::new(atom(UnitId::Watt)),
        reference,
    };
    assert_ne!(logarithm(Some(UnitId::Watt)), logarithm(None));
}

#[test]
fn literals_are_compared_by_value() {
    assert_eq!(number("2/4"), number("1/2"));
}

#[cfg(feature = "serde")]
mod wire {
    use super::*;

    #[track_caller]
    fn assert_read(json: &str, expected: UnitExpression) {
        assert_eq!(
            serde_json::from_str::<UnitExpression>(json).unwrap(),
            expected
        );
    }

    #[track_caller]
    fn assert_refused(json: &str, reason: &str) {
        let error = serde_json::from_str::<UnitExpression>(json)
            .expect_err(json)
            .to_string();
        assert!(
            error.contains(reason),
            "{json}: expected `{reason}`, found `{error}`"
        );
    }

    #[test]
    fn an_absent_prefix_is_left_out() {
        assert_eq!(
            serde_json::to_string(&atom(UnitId::Meter)).unwrap(),
            r#"{"kind":"Atom","value":{"id":"Meter"}}"#
        );
    }

    #[test]
    fn an_absent_reference_is_left_out() {
        let logarithm = Log {
            op: LogOp::Ln,
            argument: Box::new(atom(UnitId::Count)),
            reference: None,
        };
        assert_eq!(
            serde_json::to_string(&logarithm).unwrap(),
            r#"{"kind":"Log","value":{"op":"Ln","argument":{"kind":"Atom","value":{"id":"Count"}}}}"#
        );
    }

    #[test]
    fn a_null_prefix_is_read_as_none() {
        assert_read(
            r#"{"kind": "Atom", "value": {"id": "Meter", "prefix": null}}"#,
            atom(UnitId::Meter),
        );
    }

    #[test]
    fn a_missing_prefix_is_read_as_none() {
        assert_read(
            r#"{"kind": "Atom", "value": {"id": "Meter"}}"#,
            atom(UnitId::Meter),
        );
    }

    #[test]
    fn a_missing_and_a_null_reference_are_read_as_none() {
        let expected = Log {
            op: LogOp::Log10,
            argument: Box::new(atom(UnitId::Watt)),
            reference: None,
        };
        let watt = r#"{"kind": "Atom", "value": {"id": "Watt"}}"#;
        for end in ["", r#", "reference": null"#] {
            assert_read(
                &format!(
                    r#"{{"kind": "Log", "value": {{"op": "Log10", "argument": {watt}{end}}}}}"#
                ),
                expected.clone(),
            );
        }
    }

    #[test]
    fn a_prefix_that_the_unit_does_not_admit_is_read() {
        assert_read(
            r#"{"kind": "Atom", "value": {"id": "Kilogram", "prefix": "Kilo"}}"#,
            Atom {
                id: UnitId::Kilogram,
                prefix: Some(SiPrefix::Kilo),
            },
        );
    }

    #[test]
    fn the_value_may_come_before_the_kind() {
        assert_read(
            r#"{"value": {"ratio": "1/2"}, "kind": "Literal"}"#,
            number("1/2"),
        );
    }

    #[test]
    fn a_misspelled_prefix_is_refused() {
        assert_refused(
            r#"{"kind": "Atom", "value": {"id": "Meter", "prefx": "Kilo"}}"#,
            "unknown field `prefx`",
        );
    }

    #[test]
    fn an_unknown_field_beside_the_kind_is_refused() {
        assert_refused(
            r#"{"kind": "Atom", "value": {"id": "Meter"}, "power": 2}"#,
            "power",
        );
    }

    #[test]
    fn a_repeated_field_is_refused() {
        assert_refused(
            r#"{"kind": "Atom", "value": {"id": "Meter", "id": "Second"}}"#,
            "duplicate field `id`",
        );
    }

    #[test]
    fn a_repeated_field_in_a_value_before_its_kind_is_refused() {
        assert_refused(
            r#"{"value": {"ratio": "1", "ratio": "2"}, "kind": "Literal"}"#,
            "duplicate field `ratio`",
        );
    }

    #[test]
    fn a_unit_unknown_to_this_version_is_refused() {
        assert_refused(
            r#"{"kind": "Atom", "value": {"id": "Furlong"}}"#,
            "unknown variant `Furlong`",
        );
    }
}
