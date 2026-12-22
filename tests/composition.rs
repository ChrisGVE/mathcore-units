//! Composed units: which units each one is a product of, the factor between the
//! product and the unit, and the rules that every composition obeys.

mod exact_decimal;

use exact_decimal::exact;
use mathcore_units::UnitId::{self, *};
use mathcore_units::{catalog, Conversion, Dimension, Scale, UnitSpec};

/// The units that are composed.
fn composed() -> impl Iterator<Item = &'static UnitSpec> {
    catalog::all()
        .iter()
        .filter(|spec| !spec.composition.is_empty())
}

/// The size of a unit that converts by a factor only.
fn linear_scale(id: UnitId) -> Option<Scale> {
    match catalog::lookup(id).conversion {
        Conversion::Linear { scale } => Some(scale.into()),
        _ => None,
    }
}

/// The factor k in: unit = k · product of its parts.
fn factor(spec: &UnitSpec) -> Scale {
    let size = |id| linear_scale(id).expect("the unit and its parts are linear");
    let whole = size(spec.id);
    let (mut ratio, mut pi) = (whole.ratio().clone(), whole.pi());
    for &(part, exponent) in spec.composition {
        let part = size(part);
        ratio /= part.ratio().pow(exponent);
        pi -= part.pi() * exponent;
    }
    Scale::new(ratio, pi)
}

/// The parts of a unit with their exponents.
type Parts = &'static [(UnitId, i32)];

/// The composed units, each with its parts and the factor k.
const COMPOSED: &[(UnitId, Parts, &str)] = &[
    (Hertz, &[(Second, -1)], "1"),
    (Newton, &[(Kilogram, 1), (Meter, 1), (Second, -2)], "1"),
    (Pascal, &[(Newton, 1), (Meter, -2)], "1"),
    (Joule, &[(Newton, 1), (Meter, 1)], "1"),
    (Watt, &[(Joule, 1), (Second, -1)], "1"),
    (Coulomb, &[(Ampere, 1), (Second, 1)], "1"),
    (Volt, &[(Watt, 1), (Ampere, -1)], "1"),
    (Farad, &[(Coulomb, 1), (Volt, -1)], "1"),
    (Ohm, &[(Volt, 1), (Ampere, -1)], "1"),
    (Siemens, &[(Ampere, 1), (Volt, -1)], "1"),
    (Weber, &[(Volt, 1), (Second, 1)], "1"),
    (Tesla, &[(Weber, 1), (Meter, -2)], "1"),
    (Henry, &[(Weber, 1), (Ampere, -1)], "1"),
    (Lumen, &[(Candela, 1), (Steradian, 1)], "1"),
    (Lux, &[(Lumen, 1), (Meter, -2)], "1"),
    (Becquerel, &[(Second, -1)], "1"),
    (Gray, &[(Joule, 1), (Kilogram, -1)], "1"),
    (Sievert, &[(Joule, 1), (Kilogram, -1)], "1"),
    (Katal, &[(Mole, 1), (Second, -1)], "1"),
    (Liter, &[(Meter, 3)], "0.001"),
    // The elementary charge in coulombs.
    (Electronvolt, &[(Coulomb, 1), (Volt, 1)], "1.602176634e-19"),
    (Barn, &[(Meter, 2)], "1e-28"),
    (Jansky, &[(Watt, 1), (Meter, -2), (Hertz, -1)], "1e-26"),
    (Hectare, &[(Meter, 2)], "10000"),
    (WattHour, &[(Watt, 1), (Hour, 1)], "1"),
    (AmpereHour, &[(Ampere, 1), (Hour, 1)], "1"),
    (VoltAmpere, &[(Volt, 1), (Ampere, 1)], "1"),
    (Var, &[(Volt, 1), (Ampere, 1)], "1"),
    // Standard gravity in metres per second squared.
    (
        KilogramForce,
        &[(Kilogram, 1), (Meter, 1), (Second, -2)],
        "9.80665",
    ),
    (Knot, &[(NauticalMile, 1), (Hour, -1)], "1"),
    (KilometerPerHour, &[(Meter, 1), (Hour, -1)], "1000"),
    (RevolutionPerMinute, &[(Revolution, 1), (Minute, -1)], "1"),
    // The centimetre in metres, here and in the erg.
    (Dyne, &[(Gram, 1), (Meter, 1), (Second, -2)], "0.01"),
    (Erg, &[(Dyne, 1), (Meter, 1)], "0.01"),
    (Poise, &[(Pascal, 1), (Second, 1)], "0.1"),
    (Stokes, &[(Meter, 2), (Second, -1)], "0.0001"),
    (Slug, &[(PoundForce, 1), (Second, 2), (Foot, -1)], "1"),
    (GallonUS, &[(Inch, 3)], "231"),
    (FootPound, &[(Foot, 1), (PoundForce, 1)], "1"),
    (Horsepower, &[(FootPound, 1), (Second, -1)], "550"),
    // Standard gravity again.
    (
        PoundForce,
        &[(Pound, 1), (Meter, 1), (Second, -2)],
        "9.80665",
    ),
    (PoundPerSquareInch, &[(PoundForce, 1), (Inch, -2)], "1"),
    (
        KilopoundPerSquareInch,
        &[(PoundForce, 1), (Inch, -2)],
        "1000",
    ),
    (PoundPerSquareFoot, &[(PoundForce, 1), (Foot, -2)], "1"),
    (MilePerHour, &[(Mile, 1), (Hour, -1)], "1"),
    (Acre, &[(Foot, 2)], "43560"),
    (Roentgen, &[(Coulomb, 1), (Kilogram, -1)], "0.000258"),
];

#[test]
fn the_composed_units_have_these_parts_and_no_other_unit_has_any() {
    let actual: Vec<_> = composed().map(|spec| (spec.id, spec.composition)).collect();
    let expected: Vec<_> = COMPOSED.iter().map(|&(id, parts, _)| (id, parts)).collect();
    assert_eq!(actual, expected);
}

#[test]
fn the_factor_of_each_composed_unit_follows_from_the_scales() {
    for &(id, _, k) in COMPOSED {
        assert_eq!(
            factor(catalog::lookup(id)),
            Scale::new(exact(k), 0),
            "{id:?}"
        );
    }
}

#[test]
fn a_composition_has_the_dimension_of_its_unit() {
    for spec in composed() {
        let product =
            Dimension::from_exponents(spec.composition.iter().flat_map(|&(part, power)| {
                let part = catalog::lookup(part).dimension.iter();
                part.map(move |&(base, exponent)| (base, exponent * power))
            }));
        assert_eq!(product, spec.dimension(), "{:?}", spec.id);
    }
}

#[test]
fn a_composed_unit_and_its_parts_convert_by_a_factor_only() {
    for spec in composed() {
        assert!(linear_scale(spec.id).is_some(), "{:?}", spec.id);
        for &(part, _) in spec.composition {
            assert!(linear_scale(part).is_some(), "{part:?} in {:?}", spec.id);
        }
    }
}

#[test]
fn following_the_compositions_always_ends_at_units_that_are_not_composed() {
    // One step replaces every composed unit by its parts. Without a cycle the
    // longest path is shorter than the number of units.
    for spec in composed() {
        let mut units = vec![spec.id];
        for _ in UnitId::ALL {
            units = units
                .iter()
                .flat_map(|&id| catalog::lookup(id).composition)
                .map(|&(part, _)| part)
                .collect();
            units.sort();
            units.dedup();
        }
        assert_eq!(units, [], "{:?} is part of a cycle", spec.id);
    }
}

#[test]
fn a_composition_names_each_part_once_with_an_exponent_that_is_not_zero() {
    for spec in composed() {
        let mut parts: Vec<UnitId> = spec.composition.iter().map(|&(part, _)| part).collect();
        parts.sort();
        parts.dedup();
        assert_eq!(parts.len(), spec.composition.len(), "{:?}", spec.id);
        assert!(
            spec.composition.iter().all(|&(_, exponent)| exponent != 0),
            "{:?}",
            spec.id
        );
    }
}
