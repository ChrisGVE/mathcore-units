//! The wire format against the golden fixtures of `tests/fixtures/wire`: every
//! exchanged value is written as exactly its fixture and read back from it. The
//! module `tolerance` holds documents that are read although the crate writes them
//! in another form, and `refusal` those that must not be read.
//!
//! The fixtures are written by hand from the specification, never by dumping what
//! the crate produces. A file per enum without data lists all its names; every
//! other type has a file per case, named after the type.

#![cfg(feature = "serde")]

#[path = "serde_roundtrip/refusal.rs"]
mod refusal;

use mathcore_units::UnitExpression::{self, Atom, Binary, Literal, Log, Unary};
use mathcore_units::{
    BaseDim, BigRational, BinaryOp, ConstantId, Dimension, LogOp, Scale, SiPrefix, System, UnaryOp,
    UnitId,
};
use serde::de::DeserializeOwned;
use serde::Serialize;
use std::fmt::Debug;

fn atom(id: UnitId) -> UnitExpression {
    Atom { id, prefix: None }
}

fn prefixed(prefix: SiPrefix, id: UnitId) -> UnitExpression {
    Atom {
        id,
        prefix: Some(prefix),
    }
}

fn binary(op: BinaryOp, left: UnitExpression, right: UnitExpression) -> UnitExpression {
    Binary {
        op,
        left: Box::new(left),
        right: Box::new(right),
    }
}

fn inverse(child: UnitExpression) -> UnitExpression {
    Unary {
        op: UnaryOp::Inv,
        child: Box::new(child),
    }
}

fn fraction(numerator: i32, denominator: i32) -> BigRational {
    BigRational::new(numerator.into(), denominator.into())
}

mod golden {
    use super::*;
    use serde::de::value::{MapDeserializer, StrDeserializer};
    use serde::de::{Deserialize, Error};
    use std::collections::BTreeSet;
    use std::fmt::{self, Display, Formatter};
    use std::fs;

    const FIXTURES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/wire");

    fn fixture(name: &str) -> String {
        let path = format!("{FIXTURES}/{name}.json");
        fs::read_to_string(&path).unwrap_or_else(|error| panic!("{path}: {error}"))
    }

    /// The fixtures whose name starts with the name of a type, without that name.
    fn fixture_cases(type_name: &str) -> BTreeSet<String> {
        fs::read_dir(FIXTURES)
            .unwrap()
            .filter_map(|entry| {
                let file = entry.unwrap().file_name().into_string().unwrap();
                let case = file.strip_prefix(type_name)?.strip_prefix('_')?;
                Some(case.strip_suffix(".json")?.to_owned())
            })
            .collect()
    }

    /// Checks both directions. Comparing the text, and not the parsed document,
    /// also pins the order of the fields and how numbers are written.
    #[track_caller]
    fn assert_fixture<T>(name: &str, value: &T)
    where
        T: Serialize + DeserializeOwned + PartialEq + Debug,
    {
        let text = fixture(name);
        let written = serde_json::to_string_pretty(value).unwrap();
        assert_eq!(written, text.trim_end(), "writing {name}");
        let read: T = serde_json::from_str(&text).unwrap_or_else(|error| panic!("{name}: {error}"));
        assert_eq!(&read, value, "reading {name}");
    }

    /// Checks all cases of a type, and that no fixture of it is left without one.
    #[track_caller]
    fn assert_fixtures<T>(type_name: &str, cases: &[(&str, T)])
    where
        T: Serialize + DeserializeOwned + PartialEq + Debug,
    {
        for (case, value) in cases {
            assert_fixture(&format!("{type_name}_{case}"), value);
        }
        let checked: BTreeSet<String> = cases.iter().map(|(case, _)| case.to_string()).collect();
        assert_eq!(checked, fixture_cases(type_name));
    }

    /// Checks an enum without data, whose fixture is the list of its names, and
    /// that the list is complete.
    #[track_caller]
    fn assert_names<T>(name: &str, variants: &[T])
    where
        T: Serialize + DeserializeOwned + PartialEq + Debug + Clone,
    {
        assert_fixture(name, &variants.to_vec());
        let names: Vec<String> = serde_json::from_str(&fixture(name)).unwrap();
        let refusal = T::deserialize(StrDeserializer::<Refusal>::new("?")).unwrap_err();
        assert_eq!(names, refusal.accepted_variants, "all names of {name}");
    }

    /// An error that keeps the names a reader would have accepted. It finds the
    /// variants of an enum that has no `ALL` slice, so that a variant added
    /// without a fixture is noticed.
    #[derive(Debug)]
    struct Refusal {
        accepted_variants: &'static [&'static str],
    }

    impl Error for Refusal {
        fn custom<T: Display>(message: T) -> Self {
            panic!("expected an unknown variant, found: {message}");
        }

        fn unknown_variant(_: &str, expected: &'static [&'static str]) -> Self {
            Self {
                accepted_variants: expected,
            }
        }
    }

    impl Display for Refusal {
        fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
            write!(formatter, "expected one of {:?}", self.accepted_variants)
        }
    }

    impl std::error::Error for Refusal {}

    #[test]
    fn base_dimensions() {
        assert_names("base_dim", BaseDim::ALL);
    }

    #[test]
    fn systems() {
        assert_names("system", &[System::SI, System::Imperial, System::None]);
    }

    #[test]
    fn units() {
        assert_names("unit_id", UnitId::ALL);
    }

    #[test]
    fn constants() {
        assert_names("constant_id", ConstantId::ALL);
    }

    #[test]
    fn prefixes() {
        assert_names("si_prefix", SiPrefix::ALL);
    }

    #[test]
    fn binary_operators() {
        use BinaryOp::{Add, Div, Mul, Pow, Sub};
        assert_names("binary_op", &[Mul, Div, Pow, Add, Sub]);
    }

    #[test]
    fn unary_operators() {
        assert_names("unary_op", &[UnaryOp::Neg, UnaryOp::Inv]);
    }

    #[test]
    fn logarithmic_operators() {
        assert_names(
            "log_op",
            &[LogOp::Log10, LogOp::Log2, LogOp::Ln, LogOp::Exp],
        );
    }

    #[test]
    fn dimensions() {
        use BaseDim::{Amount, Angle, Current, Length, Luminosity, Mass, Temperature, Time};
        let every_base = [
            (Length, 1),
            (Mass, 2),
            (Time, 3),
            (Current, 4),
            (Temperature, 5),
            (Amount, 6),
            (Luminosity, 7),
            (Angle, 8),
        ];
        let volt = [(Length, 2), (Mass, 1), (Time, -3), (Current, -1)];
        let dimension =
            |exponents: &[(BaseDim, i32)]| Dimension::from_exponents(exponents.iter().copied());
        assert_fixtures(
            "dimension",
            &[
                ("dimensionless", dimension(&[])),
                ("one_base", dimension(&[(Angle, 1)])),
                ("several_bases", dimension(&volt)),
                ("negative_exponents", dimension(&[(Time, -1), (Amount, -2)])),
                ("every_base", dimension(&every_base)),
                (
                    "extreme_exponents",
                    dimension(&[(Length, i32::MAX), (Time, i32::MIN)]),
                ),
            ],
        );
    }

    #[test]
    fn scales() {
        let ten = BigRational::from_integer(10.into());
        let one_and_a_little = fraction(1, 1) + ten.pow(-40);
        assert_fixtures(
            "scale",
            &[
                ("integer", Scale::new(fraction(1000, 1), 0)),
                ("fraction", Scale::new(fraction(5, 9), 0)),
                ("negative", Scale::new(fraction(-5, 9), 0)),
                ("zero", Scale::new(fraction(0, 1), 0)),
                ("pi", Scale::new(fraction(1, 180), 1)),
                ("negative_power_of_pi", Scale::new(fraction(648_000, 1), -1)),
                ("beyond_128_bits", Scale::new(one_and_a_little, 0)),
            ],
        );
    }

    #[test]
    fn expressions() {
        let square_centimeter = binary(
            BinaryOp::Pow,
            prefixed(SiPrefix::Centi, UnitId::Meter),
            Literal(Scale::new(fraction(2, 1), 0)),
        );
        assert_fixtures(
            "expression",
            &[
                ("atom", atom(UnitId::Meter)),
                ("atom_with_prefix", prefixed(SiPrefix::Kilo, UnitId::Meter)),
                ("literal", Literal(Scale::new(fraction(1, 180), 1))),
                (
                    "binary",
                    binary(BinaryOp::Div, atom(UnitId::Meter), atom(UnitId::Second)),
                ),
                ("unary", inverse(atom(UnitId::Second))),
                (
                    "log",
                    Log {
                        op: LogOp::Ln,
                        argument: Box::new(atom(UnitId::Count)),
                        reference: None,
                    },
                ),
                (
                    "log_with_reference",
                    Log {
                        op: LogOp::Log10,
                        argument: Box::new(prefixed(SiPrefix::Milli, UnitId::Watt)),
                        reference: Some(UnitId::Watt),
                    },
                ),
                (
                    "compound",
                    binary(
                        BinaryOp::Mul,
                        atom(UnitId::Watt),
                        inverse(square_centimeter),
                    ),
                ),
            ],
        );
    }

    #[test]
    fn every_kind_of_expression_has_a_fixture() {
        let kinds: BTreeSet<String> = fixture_cases("expression")
            .iter()
            .map(|case| {
                let text = fixture(&format!("expression_{case}"));
                let document: serde_json::Value = serde_json::from_str(&text).unwrap();
                document["kind"].as_str().unwrap().to_owned()
            })
            .collect();
        let unknown = MapDeserializer::<_, Refusal>::new([("kind", "?")].into_iter());
        let refusal = UnitExpression::deserialize(unknown).unwrap_err();
        let accepted = refusal
            .accepted_variants
            .iter()
            .map(|kind| kind.to_string());
        assert_eq!(kinds, accepted.collect());
    }
}

mod tolerance {
    use super::*;

    #[test]
    fn null_options_are_read_as_none_in_a_value_before_its_kind() {
        let json = r#"{
            "value": {
                "reference": null,
                "argument": {"value": {"prefix": null, "id": "Watt"}, "kind": "Atom"},
                "op": "Log10"
            },
            "kind": "Log"
        }"#;
        let expected = Log {
            op: LogOp::Log10,
            argument: Box::new(atom(UnitId::Watt)),
            reference: None,
        };
        assert_eq!(
            serde_json::from_str::<UnitExpression>(json).unwrap(),
            expected
        );
    }

    #[test]
    fn fifty_nested_operators_are_written_and_read() {
        const DEPTH: usize = 50;
        let expression = (0..DEPTH).fold(atom(UnitId::Second), |child, _| inverse(child));
        let json = [
            r#"{"kind":"Unary","value":{"op":"Inv","child":"#.repeat(DEPTH),
            r#"{"kind":"Atom","value":{"id":"Second"}}"#.to_owned(),
            "}}".repeat(DEPTH),
        ]
        .concat();
        assert_eq!(serde_json::to_string(&expression).unwrap(), json);
        assert_eq!(
            serde_json::from_str::<UnitExpression>(&json).unwrap(),
            expression
        );
    }
}
