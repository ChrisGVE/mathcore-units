//! `SiPrefix`: the exponent, symbol and name of every prefix, as the SI Brochure
//! (9th edition as updated in 2022, table 7) gives them.

use mathcore_units::SiPrefix::{self, *};

const SI_BROCHURE: [(SiPrefix, i32, &str, &str); 24] = [
    (Quecto, -30, "q", "quecto"),
    (Ronto, -27, "r", "ronto"),
    (Yocto, -24, "y", "yocto"),
    (Zepto, -21, "z", "zepto"),
    (Atto, -18, "a", "atto"),
    (Femto, -15, "f", "femto"),
    (Pico, -12, "p", "pico"),
    (Nano, -9, "n", "nano"),
    (Micro, -6, "\u{3BC}", "micro"),
    (Milli, -3, "m", "milli"),
    (Centi, -2, "c", "centi"),
    (Deci, -1, "d", "deci"),
    (Deca, 1, "da", "deca"),
    (Hecto, 2, "h", "hecto"),
    (Kilo, 3, "k", "kilo"),
    (Mega, 6, "M", "mega"),
    (Giga, 9, "G", "giga"),
    (Tera, 12, "T", "tera"),
    (Peta, 15, "P", "peta"),
    (Exa, 18, "E", "exa"),
    (Zetta, 21, "Z", "zetta"),
    (Yotta, 24, "Y", "yotta"),
    (Ronna, 27, "R", "ronna"),
    (Quetta, 30, "Q", "quetta"),
];

#[test]
fn all_prefixes_are_listed_from_smallest_to_largest() {
    assert_eq!(SiPrefix::ALL, SI_BROCHURE.map(|(prefix, ..)| prefix));
}

#[test]
fn exponents_are_those_of_the_si() {
    for (prefix, exponent, ..) in SI_BROCHURE {
        assert_eq!(prefix.exponent(), exponent, "{prefix:?}");
    }
}

#[test]
fn symbols_are_those_of_the_si() {
    for (prefix, _, symbol, _) in SI_BROCHURE {
        assert_eq!(prefix.symbol(), symbol, "{prefix:?}");
    }
}

#[test]
fn names_are_those_of_the_si() {
    for (prefix, .., name) in SI_BROCHURE {
        assert_eq!(prefix.name(), name, "{prefix:?}");
    }
}

#[test]
fn only_centi_deci_deca_and_hecto_are_not_powers_of_1000() {
    let others: Vec<_> = SiPrefix::ALL
        .iter()
        .copied()
        .filter(|prefix| !prefix.is_power_of_1000())
        .collect();
    assert_eq!(others, [Centi, Deci, Deca, Hecto]);
}

#[test]
fn prefix_data_is_available_in_constants() {
    const EXPONENT: i32 = Kilo.exponent();
    const SYMBOL: &str = Kilo.symbol();
    const NAME: &str = Kilo.name();
    const POWER_OF_1000: bool = Kilo.is_power_of_1000();
    assert_eq!(
        (EXPONENT, SYMBOL, NAME, POWER_OF_1000),
        (3, "k", "kilo", true)
    );
}
