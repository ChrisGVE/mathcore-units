//! The catalog: every unit has one entry, and each entry has the dimension,
//! system, prefix policy and exact conversion that the definition of the unit
//! gives it. Symbols and names are in `catalog_names.rs`, compositions in
//! `composition.rs`.

mod exact_decimal;

use exact_decimal::exact;
use mathcore_units::BaseDim::{self, *};
use mathcore_units::UnitId::{self, *};
use mathcore_units::{
    catalog, BigRational, ConstantId, Conversion, LogBase, LogQuantity, PrefixPolicy, Scale,
    StaticScale, System,
};

/// Whether `names`, separated by spaces, contain the name of the unit.
fn contain(names: &str, id: UnitId) -> bool {
    names
        .split_whitespace()
        .any(|name| name == format!("{id:?}"))
}

#[test]
fn every_unit_has_one_entry_in_the_order_of_the_identifiers() {
    let entries: Vec<UnitId> = catalog::all().iter().map(|spec| spec.id).collect();
    assert_eq!(entries, UnitId::ALL);
}

#[test]
fn looking_up_a_unit_finds_its_own_entry() {
    for &id in UnitId::ALL {
        assert_eq!(catalog::lookup(id).id, id);
    }
}

/// The units of each dimension.
const UNITS_BY_DIMENSION: &[(&[(BaseDim, i32)], &str)] = &[
    // No dimension
    (
        &[],
        "Steradian Decibel Neper Count Percent PerMille PartsPerMillion \
         PartsPerBillion",
    ),
    // Length, area, volume
    (
        &[(Length, 1)],
        "Meter AstronomicalUnit LightYear Parsec NauticalMile Foot Inch Yard Mile \
         SolarRadius EarthRadius",
    ),
    (&[(Length, 2)], "Barn Hectare Acre"),
    (
        &[(Length, 3)],
        "Liter GallonUK QuartUK PintUK FluidOunceUK GallonUS QuartUS PintUS \
         FluidOunceUS",
    ),
    // The other base dimensions
    (
        &[(Mass, 1)],
        "Kilogram Tonne Gram Pound Ounce Slug Grain Carat SolarMass EarthMass \
         JupiterMass LunarMass ElectronMass ProtonMass NeutronMass AtomicMassUnit",
    ),
    (&[(Time, 1)], "Second Minute Hour Day Year"),
    (&[(Current, 1)], "Ampere"),
    (
        &[(Temperature, 1)],
        "Kelvin DegreeCelsius DegreeFahrenheit DegreeRankine",
    ),
    (&[(Amount, 1)], "Mole"),
    (&[(Luminosity, 1)], "Candela Lumen"),
    (
        &[(Angle, 1)],
        "Radian Degree ArcMinute ArcSecond Revolution",
    ),
    // Motion and mechanics
    (&[(Time, -1)], "Hertz Becquerel Curie"),
    (&[(Time, -1), (Angle, 1)], "RevolutionPerMinute"),
    (
        &[(Length, 1), (Time, -1)],
        "Knot KilometerPerHour MilePerHour",
    ),
    (
        &[(Length, 1), (Mass, 1), (Time, -2)],
        "Newton KilogramForce Dyne PoundForce",
    ),
    (
        &[(Length, -1), (Mass, 1), (Time, -2)],
        "Pascal Bar Torr Atmosphere Mmhg PoundPerSquareInch KilopoundPerSquareInch \
         PoundPerSquareFoot DecibelSpl",
    ),
    (
        &[(Length, 2), (Mass, 1), (Time, -2)],
        "Joule Electronvolt WattHour Calorie Erg FootPound BritishThermalUnit",
    ),
    (
        &[(Length, 2), (Mass, 1), (Time, -3)],
        "Watt VoltAmpere Var Horsepower DecibelMilliwatt DecibelWatt SolarLuminosity",
    ),
    (&[(Length, -1), (Mass, 1), (Time, -1)], "Poise"),
    (&[(Length, 2), (Time, -1)], "Stokes"),
    // Electricity and magnetism
    (&[(Time, 1), (Current, 1)], "Coulomb AmpereHour"),
    (&[(Length, 2), (Mass, 1), (Time, -3), (Current, -1)], "Volt"),
    (
        &[(Length, -2), (Mass, -1), (Time, 4), (Current, 2)],
        "Farad",
    ),
    (&[(Length, 2), (Mass, 1), (Time, -3), (Current, -2)], "Ohm"),
    (
        &[(Length, -2), (Mass, -1), (Time, 3), (Current, 2)],
        "Siemens",
    ),
    (
        &[(Length, 2), (Mass, 1), (Time, -2), (Current, -1)],
        "Weber",
    ),
    (&[(Mass, 1), (Time, -2), (Current, -1)], "Tesla Gauss"),
    (
        &[(Length, 2), (Mass, 1), (Time, -2), (Current, -2)],
        "Henry",
    ),
    // Light, radiation, chemistry
    (&[(Length, -2), (Luminosity, 1)], "Lux"),
    (&[(Mass, 1), (Time, -2)], "Jansky"),
    (&[(Length, 2), (Time, -2)], "Gray Sievert"),
    (&[(Mass, -1), (Time, 1), (Current, 1)], "Roentgen"),
    (&[(Time, -1), (Amount, 1)], "Katal"),
];

#[test]
fn every_unit_has_the_dimension_of_its_quantity() {
    for spec in catalog::all() {
        // A unit listed under no dimension, or under two, fails as well.
        let expected: Vec<_> = UNITS_BY_DIMENSION
            .iter()
            .filter(|(_, units)| contain(units, spec.id))
            .map(|&(dimension, _)| dimension)
            .collect();
        assert_eq!([spec.dimension], expected[..], "{:?}", spec.id);
    }
}

#[test]
fn the_owned_dimension_has_the_exponents_of_the_entry() {
    // A `Dimension` yields sorted, non-zero exponents, so the entry has them too.
    for spec in catalog::all() {
        let owned: Vec<_> = spec.dimension().iter().collect();
        assert_eq!(owned, spec.dimension, "{:?}", spec.id);
    }
}

#[test]
fn a_unit_outside_the_customary_and_neutral_ones_belongs_to_the_si() {
    let imperial =
        "Foot Inch Yard Mile Pound Ounce Slug Grain GallonUK QuartUK PintUK FluidOunceUK \
        GallonUS QuartUS PintUS FluidOunceUS DegreeFahrenheit DegreeRankine FootPound \
        BritishThermalUnit Horsepower PoundForce PoundPerSquareInch KilopoundPerSquareInch \
        PoundPerSquareFoot MilePerHour Acre";
    let neutral = "Decibel Neper Count Percent PerMille PartsPerMillion PartsPerBillion";
    for spec in catalog::all() {
        let expected = if contain(imperial, spec.id) {
            System::Imperial
        } else if contain(neutral, spec.id) {
            System::None
        } else {
            System::SI
        };
        assert_eq!(spec.system, expected, "{:?}", spec.id);
    }
}

#[test]
fn a_unit_admits_the_prefixes_it_is_written_with() {
    let every_prefix =
        "Meter Second Ampere Kelvin Mole Candela Radian Steradian Hertz Newton Pascal Joule \
        Watt Coulomb Volt Farad Ohm Siemens Weber Tesla Henry Lumen Lux Becquerel Gray \
        Sievert Katal Liter Electronvolt Bar Torr Barn Jansky WattHour AmpereHour VoltAmpere \
        Var Calorie Gram Dyne Erg Poise Stokes Gauss Curie Roentgen AtomicMassUnit";
    let multiples = "Year LightYear Parsec Tonne";
    for spec in catalog::all() {
        let expected = if contain(every_prefix, spec.id) {
            PrefixPolicy::SiDecimal
        } else if contain(multiples, spec.id) {
            PrefixPolicy::SiMultiples
        } else {
            PrefixPolicy::None
        };
        assert_eq!(spec.applies_prefix, expected, "{:?}", spec.id);
    }
}

type Sizes = Vec<(UnitId, BigRational)>;

/// The units that are SI units, or equal to one.
const UNITS_OF_SIZE_ONE: &str =
    "Meter Kilogram Second Ampere Kelvin Mole Candela Radian Steradian Hertz Newton Pascal \
    Joule Watt Coulomb Volt Farad Ohm Siemens Weber Tesla Henry Lumen Lux Becquerel Gray \
    Sievert Katal VoltAmpere Var Count";

fn sizes_of_one() -> Sizes {
    UnitId::ALL
        .iter()
        .filter(|&&id| contain(UNITS_OF_SIZE_ONE, id))
        .map(|&id| (id, exact("1")))
        .collect()
}

fn sizes_of_conventional_units() -> Sizes {
    let hour = || exact("3600");
    let julian_year = || exact("365.25") * exact("24") * hour();
    let atmosphere = || exact("101325");
    let standard_gravity = || exact("9.80665");
    let nautical_mile = || exact("1852");
    vec![
        (Liter, exact("0.1").pow(3)),
        (Minute, exact("60")),
        (Hour, hour()),
        (Day, exact("24") * hour()),
        (Year, julian_year()),
        // The elementary charge moved through one volt.
        (Electronvolt, exact("1.602176634e-19")),
        (AstronomicalUnit, exact("149597870700")),
        // The speed of light times the Julian year.
        (LightYear, exact("299792458") * julian_year()),
        (Bar, exact("1e5")),
        (Torr, atmosphere() / exact("760")),
        (Atmosphere, atmosphere()),
        // A millimetre of a liquid of 13 595.1 kg/m³.
        (Mmhg, exact("13595.1") * standard_gravity() * exact("0.001")),
        (Barn, exact("1e-28")),
        (Jansky, exact("1e-26")),
        (Hectare, exact("100").pow(2)),
        (Tonne, exact("1000")),
        (WattHour, hour()),
        (AmpereHour, hour()),
        (Calorie, exact("4.184")),
        (KilogramForce, standard_gravity()),
        (NauticalMile, nautical_mile()),
        (Knot, nautical_mile() / hour()),
        (KilometerPerHour, exact("1000") / hour()),
        (Curie, exact("3.7e10")),
        (Roentgen, exact("2.58e-4")),
        // 200 milligrams
        (Carat, exact("200") * exact("1e-6")),
        (Percent, exact("1e-2")),
        (PerMille, exact("1e-3")),
        (PartsPerMillion, exact("1e-6")),
        (PartsPerBillion, exact("1e-9")),
    ]
}

/// The CGS units, from the centimetre, the gram and the second.
fn sizes_of_cgs_units() -> Sizes {
    let centimetre = || exact("0.01");
    let gram = || exact("0.001");
    let dyne = || gram() * centimetre();
    vec![
        (Gram, gram()),
        (Dyne, dyne()),
        (Erg, dyne() * centimetre()),
        // dyn·s/cm²
        (Poise, dyne() / centimetre().pow(2)),
        // cm²/s
        (Stokes, centimetre().pow(2)),
        // 10⁻⁸ Wb per cm²
        (Gauss, exact("1e-8") / centimetre().pow(2)),
    ]
}

fn sizes_of_customary_units() -> Sizes {
    let foot = || exact("0.3048");
    let inch = || foot() / exact("12");
    let mile = || exact("5280") * foot();
    let pound = || exact("0.45359237");
    let pound_force = || pound() * exact("9.80665");
    let uk_gallon = || exact("4.54609") * exact("0.001");
    let us_gallon = || exact("231") * inch().pow(3);
    let rankine = || exact("5") / exact("9");
    vec![
        (Foot, foot()),
        (Inch, inch()),
        (Yard, exact("3") * foot()),
        (Mile, mile()),
        (Pound, pound()),
        (Ounce, pound() / exact("16")),
        // The mass that a pound-force accelerates by one foot per second squared.
        (Slug, pound_force() / foot()),
        (Grain, pound() / exact("7000")),
        (GallonUK, uk_gallon()),
        (QuartUK, uk_gallon() / exact("4")),
        (PintUK, uk_gallon() / exact("8")),
        (FluidOunceUK, uk_gallon() / exact("160")),
        (GallonUS, us_gallon()),
        (QuartUS, us_gallon() / exact("4")),
        (PintUS, us_gallon() / exact("8")),
        (FluidOunceUS, us_gallon() / exact("128")),
        (DegreeRankine, rankine()),
        (FootPound, foot() * pound_force()),
        // Heats a pound of water by one degree Rankine, at the 4186.8 J/(kg·K) of
        // the International Table.
        (BritishThermalUnit, exact("4186.8") * pound() * rankine()),
        (Horsepower, exact("550") * foot() * pound_force()),
        (PoundForce, pound_force()),
        (PoundPerSquareInch, pound_force() / inch().pow(2)),
        (
            KilopoundPerSquareInch,
            exact("1000") * pound_force() / inch().pow(2),
        ),
        (PoundPerSquareFoot, pound_force() / foot().pow(2)),
        (MilePerHour, mile() / exact("3600")),
        // A furlong of 660 feet by a chain of 66 feet.
        (Acre, exact("660") * exact("66") * foot().pow(2)),
    ]
}

/// The units whose size contains a power of π.
fn sizes_with_pi() -> Vec<(UnitId, Scale)> {
    let half_turn_over = |parts: &str| Scale::new(exact("1") / exact(parts), 1);
    vec![
        (Degree, half_turn_over("180")),
        (ArcMinute, half_turn_over("10800")),
        (ArcSecond, half_turn_over("648000")),
        (Revolution, Scale::new(exact("2"), 1)),
        (RevolutionPerMinute, half_turn_over("30")),
        // The distance at which an astronomical unit spans one second of arc.
        (
            Parsec,
            Scale::new(exact("648000") * exact("149597870700"), -1),
        ),
    ]
}

#[test]
fn every_linear_unit_has_the_exact_size_of_its_definition() {
    let mut sizes = sizes_with_pi();
    let rational = [
        sizes_of_one(),
        sizes_of_conventional_units(),
        sizes_of_cgs_units(),
        sizes_of_customary_units(),
    ];
    sizes.extend(
        rational
            .concat()
            .into_iter()
            .map(|(id, size)| (id, Scale::new(size, 0))),
    );

    for spec in catalog::all() {
        let actual = match spec.conversion {
            Conversion::Linear { scale } => vec![Scale::from(scale)],
            _ => vec![],
        };
        let expected: Vec<Scale> = sizes
            .iter()
            .filter(|(id, _)| *id == spec.id)
            .map(|(_, size)| size.clone())
            .collect();
        assert_eq!(actual, expected, "{:?}", spec.id);
    }
}

/// Checks a temperature scale from its readings at 273.15 K and 373.15 K.
#[track_caller]
fn assert_temperature_scale(id: UnitId, freezing: &str, boiling: &str) {
    let Conversion::Affine { scale, offset } = catalog::lookup(id).conversion else {
        panic!("{id:?} is not affine");
    };
    let degree = exact("100") / (exact(boiling) - exact(freezing));
    let zero = exact("273.15") - exact(freezing) * &degree;
    assert_eq!(Scale::from(scale), Scale::new(degree, 0));
    assert_eq!(Scale::from(offset), Scale::new(zero, 0));
}

#[test]
fn degrees_celsius_run_from_0_at_freezing_to_100() {
    assert_temperature_scale(DegreeCelsius, "0", "100");
}

#[test]
fn degrees_fahrenheit_run_from_32_at_freezing_to_212() {
    assert_temperature_scale(DegreeFahrenheit, "32", "212");
}

#[test]
fn a_logarithmic_unit_states_its_quantity_reference_base_and_factor() {
    let level = |quantity, reference, (num, exp10), base, factor| Conversion::Logarithmic {
        quantity,
        reference,
        reference_scale: StaticScale::new(num, 1, exp10, 0),
        base,
        factor,
    };
    let decibel = |reference, zero| level(LogQuantity::Power, reference, zero, LogBase::Ten, 10);
    let expected = [
        (Decibel, decibel(None, (1, 0))),
        (DecibelMilliwatt, decibel(Some(Watt), (1, -3))),
        (DecibelWatt, decibel(Some(Watt), (1, 0))),
        // 20 μPa
        (
            DecibelSpl,
            level(
                LogQuantity::Amplitude,
                Some(Pascal),
                (20, -6),
                LogBase::Ten,
                20,
            ),
        ),
        (
            Neper,
            level(LogQuantity::Amplitude, None, (1, 0), LogBase::E, 1),
        ),
    ];
    for (id, conversion) in expected {
        assert_eq!(catalog::lookup(id).conversion, conversion, "{id:?}");
    }
}

#[test]
fn a_unit_as_large_as_a_constant_names_the_constant() {
    let expected = [
        (SolarMass, ConstantId::SolarMass),
        (EarthMass, ConstantId::EarthMass),
        (JupiterMass, ConstantId::JupiterMass),
        (LunarMass, ConstantId::LunarMass),
        (ElectronMass, ConstantId::ElectronMass),
        (ProtonMass, ConstantId::ProtonMass),
        (NeutronMass, ConstantId::NeutronMass),
        (SolarRadius, ConstantId::SolarRadius),
        (EarthRadius, ConstantId::EarthRadius),
        (SolarLuminosity, ConstantId::SolarLuminosity),
        (AtomicMassUnit, ConstantId::AtomicMassUnit),
    ];
    for (unit, id) in expected {
        assert_eq!(
            catalog::lookup(unit).conversion,
            Conversion::FromConstant { id },
            "{unit:?}"
        );
    }
}
