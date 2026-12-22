//! `UnitId` and `ConstantId`: every name of the 0.1 vocabulary exists, and the
//! `ALL` slices list the names in declaration order.

use mathcore_units::{ConstantId, UnitId};
use std::fmt::Debug;

/// The unit names that consumers of 0.1 rely on. A later release may add names,
/// but never rename or remove one.
const UNIT_NAMES: &str = "
    Meter Kilogram Second Ampere Kelvin Mole Candela Radian Steradian Hertz Newton
    Pascal Joule Watt Coulomb Volt Farad Ohm Siemens Weber Tesla Henry Lumen Lux
    Becquerel Gray Sievert Katal DegreeCelsius Liter Minute Hour Day Year Degree
    ArcMinute ArcSecond Electronvolt AstronomicalUnit LightYear Parsec Bar Torr
    Atmosphere Mmhg Barn Jansky Hectare Tonne WattHour AmpereHour VoltAmpere Var
    Calorie KilogramForce NauticalMile Knot KilometerPerHour Revolution
    RevolutionPerMinute Gram Dyne Erg Poise Stokes Gauss Foot Inch Yard Mile Pound
    Ounce Slug Grain GallonUK QuartUK PintUK FluidOunceUK GallonUS QuartUS PintUS
    FluidOunceUS DegreeFahrenheit DegreeRankine FootPound BritishThermalUnit
    Horsepower PoundForce PoundPerSquareInch KilopoundPerSquareInch
    PoundPerSquareFoot MilePerHour Acre Curie Roentgen Carat Decibel
    DecibelMilliwatt DecibelWatt DecibelSpl Neper SolarMass EarthMass JupiterMass
    LunarMass ElectronMass ProtonMass NeutronMass SolarRadius EarthRadius
    SolarLuminosity AtomicMassUnit Count Percent PerMille PartsPerMillion
    PartsPerBillion
";

/// The constant names that consumers of 0.1 rely on.
const CONSTANT_NAMES: &str = "
    SpeedOfLight PlanckConstant ReducedPlanckConstant ElementaryCharge
    BoltzmannConstant AvogadroNumber GravitationalConstant FineStructureConstant
    ElectronMass ProtonMass NeutronMass ElectronChargeToMass VacuumPermittivity
    VacuumPermeability SolarMass EarthMass JupiterMass LunarMass SolarRadius
    EarthRadius SolarLuminosity AstronomicalUnit LightYear Parsec Pi E
    EulerMascheroni GoldenRatio MolarGasConstant FaradayConstant RydbergConstant
    StefanBoltzmannConstant AtomicMassUnit BohrRadius BohrMagneton NuclearMagneton
    ComptonWavelength
";

/// The names in `expected` that no identifier of `all` has.
fn missing<Id: Debug>(expected: &'static str, all: &[Id]) -> Vec<&'static str> {
    let present: Vec<String> = all.iter().map(|id| format!("{id:?}")).collect();
    expected
        .split_whitespace()
        .filter(|name| !present.iter().any(|id| id == name))
        .collect()
}

#[test]
fn every_unit_name_exists() {
    assert_eq!(missing(UNIT_NAMES, UnitId::ALL), [""; 0]);
}

#[test]
fn every_constant_name_exists() {
    assert_eq!(missing(CONSTANT_NAMES, ConstantId::ALL), [""; 0]);
}

#[test]
fn units_are_listed_once_and_in_declaration_order() {
    assert!(UnitId::ALL.windows(2).all(|pair| pair[0] < pair[1]));
}

#[test]
fn constants_are_listed_once_and_in_declaration_order() {
    assert!(ConstantId::ALL.windows(2).all(|pair| pair[0] < pair[1]));
}
