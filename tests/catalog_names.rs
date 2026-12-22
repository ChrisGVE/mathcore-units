//! The symbols, names and aliases in the catalog: each entry has exactly the
//! tokens that the vocabulary of 0.1 gives the unit.

use mathcore_units::{catalog, UnitId};

/// Unit, canonical symbol, names, aliases. Characters outside ASCII are written as
/// code points, because several have look-alikes: the ohm is U+03A9 with U+2126 as
/// alias, the minute and second of arc are primes and not quotation marks.
const TOKENS: &str = "
    Meter | m | meter meters metre metres |
    Kilogram | kg | kilogram kilograms kilogramme kilogrammes |
    Second | s | second seconds | sec
    Ampere | A | ampere amperes | amp amps
    Kelvin | K | kelvin kelvins |
    Mole | mol | mole moles |
    Candela | cd | candela candelas |
    Radian | rad | radian radians |
    Steradian | sr | steradian steradians |
    Hertz | Hz | hertz |
    Newton | N | newton newtons |
    Pascal | Pa | pascal pascals |
    Joule | J | joule joules |
    Watt | W | watt watts |
    Coulomb | C | coulomb coulombs |
    Volt | V | volt volts |
    Farad | F | farad farads |
    Ohm | \u{3A9} | ohm ohms | ohm \u{2126}
    Siemens | S | siemens |
    Weber | Wb | weber webers |
    Tesla | T | tesla teslas |
    Henry | H | henry henries henrys |
    Lumen | lm | lumen lumens |
    Lux | lx | lux |
    Becquerel | Bq | becquerel becquerels |
    Gray | Gy | gray grays |
    Sievert | Sv | sievert sieverts |
    Katal | kat | katal katals |
    DegreeCelsius | \u{B0}C | celsius degree_celsius degrees_celsius | degC \u{2103}
    Liter | L | liter liters litre litres | l
    Minute | min | minute minutes |
    Hour | h | hour hours | hr
    Day | d | day days |
    Year | yr | year years |
    Degree | \u{B0} | degree degrees | deg
    ArcMinute | \u{2032} | arcminute arcminutes | arcmin
    ArcSecond | \u{2033} | arcsecond arcseconds | arcsec
    Electronvolt | eV | electronvolt electronvolts |
    AstronomicalUnit | au | astronomical_unit astronomical_units | AU
    LightYear | ly | lightyear lightyears light_year light_years | lyr
    Parsec | pc | parsec parsecs |
    Bar | bar | bar bars |
    Torr | Torr | torr |
    Atmosphere | atm | atmosphere atmospheres |
    Mmhg | mmHg | millimeter_of_mercury millimeters_of_mercury |
    Barn | b | barn barns |
    Jansky | Jy | jansky janskys |
    Hectare | ha | hectare hectares |
    Tonne | t | tonne tonnes metric_ton metric_tons |
    WattHour | Wh | watt_hour watt_hours |
    AmpereHour | Ah | ampere_hour ampere_hours |
    VoltAmpere | VA | volt_ampere volt_amperes |
    Var | var | var vars |
    Calorie | cal | calorie calories |
    KilogramForce | kgf | kilogram_force |
    NauticalMile | nmi | nautical_mile nautical_miles |
    Knot | kn | knot knots |
    KilometerPerHour | kph | kilometer_per_hour kilometers_per_hour |
    Revolution | rev | revolution revolutions |
    RevolutionPerMinute | rpm | revolution_per_minute revolutions_per_minute |
    Gram | g | gram grams gramme grammes |
    Dyne | dyn | dyne dynes |
    Erg | erg | erg ergs |
    Poise | P | poise |
    Stokes | St | stokes |
    Gauss | G | gauss |
    Foot | ft | foot feet |
    Inch | in | inch inches |
    Yard | yd | yard yards |
    Mile | mi | mile miles |
    Pound | lb | pound pounds | lbs
    Ounce | oz | ounce ounces |
    Slug | slug | slug slugs |
    Grain | gr | grain grains |
    GallonUK | gal_uk | uk_gallon uk_gallons gallon_uk imperial_gallon imperial_gallons | uk_gal
    QuartUK | qt_uk | uk_quart uk_quarts quart_uk imperial_quart imperial_quarts | uk_qt
    PintUK | pt_uk | uk_pint uk_pints pint_uk imperial_pint imperial_pints | uk_pt
    FluidOunceUK | floz_uk | uk_fluid_ounce uk_fluid_ounces fluid_ounce_uk imperial_fluid_ounce imperial_fluid_ounces | uk_floz
    GallonUS | gal_us | us_gallon us_gallons gallon_us | usgal us_gal
    QuartUS | qt_us | us_quart us_quarts quart_us | us_qt
    PintUS | pt_us | us_pint us_pints pint_us | us_pt
    FluidOunceUS | floz_us | us_fluid_ounce us_fluid_ounces fluid_ounce_us | us_floz
    DegreeFahrenheit | \u{B0}F | fahrenheit degree_fahrenheit degrees_fahrenheit | degF \u{2109}
    DegreeRankine | \u{B0}R | rankine degree_rankine degrees_rankine | degR
    FootPound | ft_lbf | foot_pound foot_pounds | ftlbf
    BritishThermalUnit | BTU | british_thermal_unit british_thermal_units | Btu
    Horsepower | hp | horsepower |
    PoundForce | lbf | pound_force pounds_force |
    PoundPerSquareInch | psi | pound_per_square_inch pounds_per_square_inch |
    KilopoundPerSquareInch | ksi | kilopound_per_square_inch kilopounds_per_square_inch |
    PoundPerSquareFoot | psf | pound_per_square_foot pounds_per_square_foot |
    MilePerHour | mph | mile_per_hour miles_per_hour |
    Acre | acre | acre acres |
    Curie | Ci | curie curies |
    Roentgen | R | roentgen roentgens |
    Carat | ct | carat carats |
    Decibel | dB | decibel decibels |
    DecibelMilliwatt | dBm | decibel_milliwatt decibel_milliwatts |
    DecibelWatt | dBW | decibel_watt decibel_watts |
    DecibelSpl | dBSPL | decibel_spl decibels_spl | dB_SPL
    Neper | Np | neper nepers |
    SolarMass | M_sun | solar_mass solar_masses | M_\u{2299} M_\u{2609} Msun
    EarthMass | M_\u{2295} | earth_mass earth_masses | M_earth
    JupiterMass | M_J | jupiter_mass jupiter_masses | M_jup
    LunarMass | M_\u{263E} | lunar_mass lunar_masses | M_moon M_\u{263D}
    ElectronMass | m_e | electron_mass electron_masses |
    ProtonMass | m_p | proton_mass proton_masses |
    NeutronMass | m_n | neutron_mass neutron_masses |
    SolarRadius | R_sun | solar_radius solar_radii | R_\u{2299} R_\u{2609} Rsun
    EarthRadius | R_\u{2295} | earth_radius earth_radii | R_earth
    SolarLuminosity | L_sun | solar_luminosity solar_luminosities | L_\u{2299} L_\u{2609} Lsun
    AtomicMassUnit | u | dalton daltons atomic_mass_unit atomic_mass_units | Da amu
    Count | count | count counts |
    Percent | % | percent |
    PerMille | \u{2030} | permille per_mille |
    PartsPerMillion | ppm | parts_per_million |
    PartsPerBillion | ppb | parts_per_billion |
";

/// The entry of a unit as a line of [`TOKENS`].
fn line(id: UnitId) -> String {
    let spec = catalog::lookup(id);
    let (names, aliases) = (spec.names.join(" "), spec.aliases.join(" "));
    let line = format!("{id:?} | {} | {names} | {aliases}", spec.canonical_symbol);
    line.trim_end().to_owned()
}

#[test]
fn every_unit_has_the_symbol_names_and_aliases_of_the_vocabulary() {
    let expected: Vec<&str> = TOKENS.trim().lines().map(str::trim).collect();
    assert_eq!(expected.len(), UnitId::ALL.len());
    for (&id, expected) in UnitId::ALL.iter().zip(expected) {
        assert_eq!(line(id), expected);
    }
}

#[test]
fn the_display_name_is_the_first_name() {
    let celsius = catalog::lookup(UnitId::DegreeCelsius);
    assert_eq!(celsius.display_name(), "celsius");
}

#[test]
fn every_unit_has_a_display_name() {
    for spec in catalog::all() {
        assert!(!spec.display_name().is_empty(), "{:?}", spec.id);
    }
}
