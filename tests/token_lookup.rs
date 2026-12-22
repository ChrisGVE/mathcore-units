//! Token lookup: what `lookup_alias` and `lookup_with_prefix` make of the tokens
//! whose meaning was decided one by one, and what they refuse. The rules that hold
//! for every prefix and unit are in `prefix_admission.rs`.

use mathcore_units::SiPrefix::{self, *};
use mathcore_units::UnitId::{self, *};
use mathcore_units::{catalog, lookup_alias, lookup_with_prefix, PREFIXED_ALIASES};

/// Checks that each token stands for the unit without a prefix.
fn assert_units(expected: &[(&str, UnitId)]) {
    for &(token, unit) in expected {
        assert_eq!(lookup_with_prefix(token), Some((None, unit)), "{token}");
        assert_eq!(lookup_alias(token), Some(unit), "{token}");
    }
}

/// Checks that each token stands for the prefix and the unit, and is no unit by
/// itself.
fn assert_prefixed(expected: &[(&str, SiPrefix, UnitId)]) {
    for &(token, prefix, unit) in expected {
        let reading = Some((Some(prefix), unit));
        assert_eq!(lookup_with_prefix(token), reading, "{token}");
        assert_eq!(lookup_alias(token), None, "{token}");
    }
}

/// Checks that no token stands for anything.
fn assert_refused(tokens: &[&str]) {
    for token in tokens {
        assert_eq!(lookup_with_prefix(token), None, "{token:?}");
        assert_eq!(lookup_alias(token), None, "{token:?}");
    }
}

#[test]
fn every_symbol_name_and_alias_stands_for_its_unit() {
    for spec in catalog::all() {
        assert_units(&[(spec.canonical_symbol, spec.id)]);
        for token in spec.names.iter().chain(spec.aliases) {
            assert_units(&[(token, spec.id)]);
        }
    }
}

#[test]
fn a_letter_that_is_also_a_prefix_symbol_is_the_unit() {
    assert_units(&[
        ("T", Tesla),
        ("G", Gauss),
        ("m", Meter),
        ("h", Hour),
        ("d", Day),
        ("P", Poise),
        ("R", Roentgen),
    ]);
}

#[test]
fn a_unit_wins_over_a_prefixed_unit_of_the_same_spelling() {
    assert_units(&[
        ("au", AstronomicalUnit),
        ("kg", Kilogram),
        ("kilogram", Kilogram),
        ("kilograms", Kilogram),
        ("kilogramme", Kilogram),
        ("kilogrammes", Kilogram),
    ]);
}

#[test]
fn tokens_that_resemble_another_unit_keep_their_decided_meaning() {
    assert_units(&[
        ("F", Farad),
        ("\u{B0}F", DegreeFahrenheit),
        ("degF", DegreeFahrenheit),
        ("dB", Decibel),
        ("kn", Knot),
        ("rad", Radian),
        ("u", AtomicMassUnit),
        ("ct", Carat),
        ("gr", Grain),
        ("g", Gram),
        ("min", Minute),
        ("ft", Foot),
    ]);
}

#[test]
fn prefixed_symbols_are_split_into_prefix_and_unit() {
    assert_prefixed(&[
        ("TT", Tera, Tesla),
        ("Gm", Giga, Meter),
        ("ms", Milli, Second),
        ("ks", Kilo, Second),
        ("as", Atto, Second),
        ("Gs", Giga, Second),
        ("PS", Peta, Siemens),
        ("db", Deci, Barn),
        ("kt", Kilo, Tonne),
        ("mb", Milli, Barn),
        ("mbar", Milli, Bar),
        ("hbar", Hecto, Bar),
        ("km", Kilo, Meter),
        ("hm", Hecto, Meter),
        ("cm", Centi, Meter),
        ("kpc", Kilo, Parsec),
        ("Mpc", Mega, Parsec),
        ("Gyr", Giga, Year),
        ("kWh", Kilo, WattHour),
        ("kcal", Kilo, Calorie),
    ]);
}

#[test]
fn a_prefix_symbol_goes_with_an_alias() {
    assert_prefixed(&[
        ("kohm", Kilo, Ohm),
        ("M\u{2126}", Mega, Ohm),
        ("msec", Milli, Second),
        ("mamps", Milli, Ampere),
        ("ml", Milli, Liter),
        ("klyr", Kilo, LightYear),
        ("kDa", Kilo, AtomicMassUnit),
    ]);
}

#[test]
fn a_prefix_name_goes_with_a_name() {
    assert_prefixed(&[
        ("kilometer", Kilo, Meter),
        ("micrometer", Micro, Meter),
        ("micrometers", Micro, Meter),
        ("megaelectronvolt", Mega, Electronvolt),
        ("kiloohm", Kilo, Ohm),
        ("megaohm", Mega, Ohm),
        ("decameters", Deca, Meter),
        ("kilowatt_hours", Kilo, WattHour),
        ("kilolight_years", Kilo, LightYear),
    ]);
}

#[test]
fn irregular_prefixed_tokens_are_these_and_no_others() {
    let expected = [
        ("mas", Milli, ArcSecond),
        ("milliarcsecond", Milli, ArcSecond),
        ("milliarcseconds", Milli, ArcSecond),
        ("\u{3BC}as", Micro, ArcSecond),
        ("\u{B5}as", Micro, ArcSecond),
        ("microarcsecond", Micro, ArcSecond),
        ("microarcseconds", Micro, ArcSecond),
        ("kilohm", Kilo, Ohm),
        ("kilohms", Kilo, Ohm),
        ("megohm", Mega, Ohm),
        ("megohms", Mega, Ohm),
    ];
    assert_eq!(PREFIXED_ALIASES, expected);
    assert_prefixed(&expected);
}

#[test]
fn both_code_points_of_micro_are_accepted() {
    assert_prefixed(&[
        ("\u{3BC}m", Micro, Meter),
        ("\u{B5}m", Micro, Meter),
        ("\u{3BC}\u{3A9}", Micro, Ohm),
        ("\u{B5}\u{3A9}", Micro, Ohm),
    ]);
}

#[test]
fn ascii_u_is_not_micro() {
    assert_refused(&["um", "us", "uas", "uF"]);
}

#[test]
fn the_empty_string_is_refused() {
    assert_refused(&[""]);
}

#[test]
fn a_prefix_symbol_that_is_no_unit_is_refused_alone() {
    assert_refused(&[
        "q", "r", "y", "z", "a", "f", "p", "n", "\u{3BC}", "\u{B5}", "c", "da", "k", "M", "E", "Z",
        "Y", "Q",
    ]);
}

#[test]
fn a_prefix_name_is_refused_alone() {
    for prefix in SiPrefix::ALL {
        assert_refused(&[prefix.name()]);
    }
}

#[test]
fn the_kilogram_takes_no_further_prefix() {
    assert_refused(&["kkg", "mkg", "\u{3BC}kg", "kilokilogram", "millikilogram"]);
}

#[test]
fn two_prefixes_are_refused() {
    assert_refused(&[
        "mkm",
        "kkm",
        "dam\u{3BC}m",
        "millikilometer",
        "kmas",
        "kkilohm",
    ]);
}

#[test]
fn a_prefix_symbol_with_a_name_is_refused() {
    assert_refused(&["kmeter", "mseconds", "kohms", "\u{3BC}meter", "Mparsec"]);
}

#[test]
fn a_prefix_name_with_a_symbol_or_alias_is_refused() {
    assert_refused(&[
        "kilom",
        "millis",
        "megaeV",
        "kiloDa",
        "millisec",
        "kilo\u{3A9}",
    ]);
}

#[test]
fn the_wrong_case_is_refused() {
    assert_refused(&[
        "KM",
        "Km",
        "HZ",
        "hz",
        "pa",
        "Meter",
        "METER",
        "Kilometer",
        "kiloMeter",
        "KG",
        "MAS",
        "Kilohm",
    ]);
}

#[test]
fn volumes_without_a_country_are_refused() {
    assert_refused(&[
        "gal",
        "qt",
        "pt",
        "floz",
        "gallon",
        "gallons",
        "quart",
        "quarts",
        "pint",
        "pints",
        "fluid_ounce",
        "fluid_ounces",
    ]);
    assert_units(&[
        ("gal_uk", GallonUK),
        ("gal_us", GallonUS),
        ("qt_uk", QuartUK),
        ("qt_us", QuartUS),
        ("pt_uk", PintUK),
        ("pt_us", PintUS),
        ("floz_uk", FluidOunceUK),
        ("floz_us", FluidOunceUS),
    ]);
}

#[test]
fn a_glyph_of_the_sun_the_earth_or_the_moon_is_refused_alone() {
    assert_refused(&["\u{2299}", "\u{2609}", "\u{2295}", "\u{263E}", "\u{263D}"]);
}

#[test]
fn both_glyphs_of_the_sun_and_of_the_moon_are_accepted() {
    assert_units(&[
        ("M_\u{2299}", SolarMass),
        ("M_\u{2609}", SolarMass),
        ("R_\u{2299}", SolarRadius),
        ("R_\u{2609}", SolarRadius),
        ("L_\u{2299}", SolarLuminosity),
        ("L_\u{2609}", SolarLuminosity),
        ("M_\u{2295}", EarthMass),
        ("R_\u{2295}", EarthRadius),
        ("M_\u{263E}", LunarMass),
        ("M_\u{263D}", LunarMass),
    ]);
}

#[test]
fn letters_of_constants_and_dropped_units_are_refused() {
    assert_refused(&["c", "e", "rem"]);
}

#[test]
fn surrounding_and_inner_spaces_are_refused() {
    assert_refused(&[
        " ",
        " m",
        "m ",
        " km",
        "km ",
        "k m",
        "kilo meter",
        "light year",
        "\tm",
    ]);
}

#[test]
fn an_expression_is_refused() {
    assert_refused(&[
        "m/s",
        "km/s",
        "km*s",
        "m\u{B7}s",
        "m*s",
        "m^2",
        "(m)",
        "light-year",
    ]);
}
