//! Which prefixes the lookup accepts for which unit: the prefix policies, checked
//! on single units and then on every prefix with every token of the catalog, and
//! the prefixed symbols that are read back as they were printed.

mod prefixed_tokens;

use mathcore_units::SiPrefix::{self, *};
use mathcore_units::UnitId::{self, *};
use mathcore_units::{
    catalog, lookup_with_prefix, BigRational, Conversion, Scale, PREFIXED_ALIASES,
};
use prefixed_tokens::{admits, prefixed_tokens, symbols_and_aliases, symbols_of};
use std::collections::BTreeMap;

/// What the lookup makes of a token.
type Reading = Option<(Option<SiPrefix>, UnitId)>;

/// The prefixes from kilo upwards.
const MULTIPLES: [SiPrefix; 10] = [
    Kilo, Mega, Giga, Tera, Peta, Exa, Zetta, Yotta, Ronna, Quetta,
];

/// The prefixes whose symbol is accepted before a symbol of the unit.
fn accepted_symbols(unit: UnitId, symbol: &str) -> Vec<SiPrefix> {
    accepted(unit, symbol, SiPrefix::symbol)
}

/// The prefixes whose name is accepted before a name of the unit.
fn accepted_names(unit: UnitId, name: &str) -> Vec<SiPrefix> {
    accepted(unit, name, SiPrefix::name)
}

fn accepted(unit: UnitId, token: &str, spell: fn(SiPrefix) -> &'static str) -> Vec<SiPrefix> {
    let is_accepted = |&prefix: &SiPrefix| {
        let reading = lookup_with_prefix(&format!("{}{token}", spell(prefix)));
        reading == Some((Some(prefix), unit))
    };
    SiPrefix::ALL.iter().copied().filter(is_accepted).collect()
}

#[test]
fn a_unit_with_decimal_prefixes_takes_all_of_them() {
    assert_eq!(accepted_symbols(Meter, "m"), SiPrefix::ALL);
    assert_eq!(accepted_names(Meter, "meter"), SiPrefix::ALL);
}

#[test]
fn a_unit_that_is_only_scaled_up_takes_kilo_and_above() {
    for (unit, symbol, name) in [
        (Year, "yr", "year"),
        (LightYear, "ly", "lightyear"),
        (Parsec, "pc", "parsec"),
        (Tonne, "t", "tonne"),
    ] {
        assert_eq!(accepted_symbols(unit, symbol), MULTIPLES, "{unit:?}");
        assert_eq!(accepted_names(unit, name), MULTIPLES, "{unit:?}");
    }
}

#[test]
fn a_smaller_prefix_on_a_unit_that_is_only_scaled_up_is_refused() {
    for token in ["mpc", "hpc", "dapc", "myr", "millitonne", "hectoparsec"] {
        assert_eq!(lookup_with_prefix(token), None, "{token}");
    }
}

#[test]
fn a_unit_without_prefixes_takes_none() {
    for (unit, symbol, name) in [
        (Minute, "min", "minute"),
        (Hour, "h", "hour"),
        (Foot, "ft", "foot"),
        (Decibel, "dB", "decibel"),
    ] {
        assert_eq!(accepted_symbols(unit, symbol), [], "{unit:?}");
        assert_eq!(accepted_names(unit, name), [], "{unit:?}");
    }
}

#[test]
fn deca_and_deci_are_told_apart_by_the_unit_that_follows() {
    for (token, prefix, unit) in [
        ("dam", Deca, Meter),
        ("das", Deca, Second),
        ("daA", Deca, Ampere),
        // `au` takes no prefix, so this is deca and not deci.
        ("dau", Deca, AtomicMassUnit),
        // Neither `mp` nor `mu` is a unit, so these are deci and not deca.
        ("damp", Deci, Ampere),
        ("damu", Deci, AtomicMassUnit),
    ] {
        assert_eq!(lookup_with_prefix(token), Some((Some(prefix), unit)));
    }
}

/// The meaning of every token that has one: first the units, then the irregular
/// prefixed tokens, then the regular ones.
fn meanings() -> BTreeMap<String, Reading> {
    let mut meanings = BTreeMap::new();
    for spec in catalog::all() {
        for token in symbols_and_aliases(spec).chain(spec.names.iter().copied()) {
            meanings.insert(token.to_owned(), Some((None, spec.id)));
        }
    }
    for &(token, prefix, unit) in PREFIXED_ALIASES {
        meanings
            .entry(token.to_owned())
            .or_insert(Some((Some(prefix), unit)));
    }
    for token in prefixed_tokens() {
        meanings
            .entry(token.text)
            .or_insert(Some((Some(token.prefix), token.unit)));
    }
    meanings
}

#[test]
fn every_prefix_before_every_token_is_accepted_or_refused_by_the_rules() {
    let meanings = meanings();
    for &prefix in SiPrefix::ALL {
        for before in symbols_of(prefix).into_iter().chain([prefix.name()]) {
            for spec in catalog::all() {
                for after in symbols_and_aliases(spec).chain(spec.names.iter().copied()) {
                    let token = format!("{before}{after}");
                    let expected = meanings.get(&token).copied().flatten();
                    assert_eq!(lookup_with_prefix(&token), expected, "{token}");
                }
            }
        }
    }
}

#[test]
fn a_printed_prefix_and_unit_are_read_back_but_for_three_cases() {
    let mut others = Vec::new();
    for spec in catalog::all() {
        for &prefix in SiPrefix::ALL {
            let irregular = PREFIXED_ALIASES
                .iter()
                .any(|&(_, listed, unit)| (listed, unit) == (prefix, spec.id));
            if !irregular && !admits(spec.applies_prefix, prefix) {
                continue;
            }
            let printed = format!("{}{}", prefix.symbol(), spec.canonical_symbol);
            let reading = lookup_with_prefix(&printed);
            if reading != Some((Some(prefix), spec.id)) {
                others.push((prefix, spec.id, printed, reading));
            }
        }
    }
    let expected = [
        (Micro, ArcSecond, "\u{3BC}\u{2033}", None),
        (Milli, ArcSecond, "m\u{2033}", None),
        (Kilo, Gram, "kg", Some((None, Kilogram))),
        (Atto, AtomicMassUnit, "au", Some((None, AstronomicalUnit))),
    ];
    assert_eq!(
        others,
        expected.map(|(prefix, unit, printed, reading)| (
            prefix,
            unit,
            printed.to_owned(),
            reading
        ))
    );
}

#[test]
fn a_thousand_grams_are_the_kilogram_that_their_symbol_is_read_as() {
    let size = |unit| match catalog::lookup(unit).conversion {
        Conversion::Linear { scale } => Scale::from(scale),
        other => panic!("{unit:?} does not convert by a factor: {other:?}"),
    };
    let (gram, kilogram) = (size(Gram), size(Kilogram));
    let thousand = BigRational::from_integer(1000.into());
    assert_eq!(gram.ratio() * thousand, *kilogram.ratio());
    assert_eq!(gram.pi(), kilogram.pi());
}

#[test]
fn a_prefixed_arcsecond_is_read_back_from_its_own_symbols() {
    for (token, prefix) in [("mas", Milli), ("\u{3BC}as", Micro)] {
        let reading = lookup_with_prefix(token);
        assert_eq!(reading, Some((Some(prefix), ArcSecond)), "{token}");
    }
}

#[test]
fn a_prefixed_atomic_mass_unit_is_read_back_from_the_symbol_of_the_dalton() {
    assert_eq!(accepted_symbols(AtomicMassUnit, "Da"), SiPrefix::ALL);
}
