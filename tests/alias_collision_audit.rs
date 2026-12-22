//! The collision audit: no token of the catalog, with or without a prefix, can be
//! read in two ways, except for the overlaps that were examined and decided.
//!
//! The audit reads the catalog and the prefixes, not the lookup functions, so it
//! finds an ambiguity that the order of the lookup would hide.

mod prefixed_tokens;

use mathcore_units::UnitId::{self, *};
use mathcore_units::{catalog, SiPrefix, PREFIXED_ALIASES};
use prefixed_tokens::{prefixed_tokens, symbols_and_aliases, symbols_of};
use std::collections::{BTreeMap, BTreeSet};

/// The units that each symbol, name or alias stands for by itself.
fn units_by_token() -> BTreeMap<&'static str, BTreeSet<UnitId>> {
    let mut units: BTreeMap<_, BTreeSet<_>> = BTreeMap::new();
    for spec in catalog::all() {
        for token in symbols_and_aliases(spec).chain(spec.names.iter().copied()) {
            units.entry(token).or_default().insert(spec.id);
        }
    }
    units
}

/// The one unit that a token stands for by itself.
fn unit_of(token: &str) -> Option<UnitId> {
    let units = units_by_token();
    let mut found = units.get(token)?.iter().copied();
    let unit = found.next();
    assert_eq!(found.next(), None, "{token} stands for two units");
    unit
}

#[test]
fn no_token_belongs_to_two_units() {
    let mut shared = units_by_token();
    shared.retain(|_, units| units.len() > 1);
    assert_eq!(shared, BTreeMap::new());
}

#[test]
fn a_prefixed_alias_is_listed_once_and_is_no_token_of_a_unit() {
    let mut taken: BTreeSet<&str> = units_by_token().into_keys().collect();
    for &(token, ..) in PREFIXED_ALIASES {
        assert!(taken.insert(token), "{token} is taken already");
    }
}

#[test]
fn a_prefixed_alias_is_no_regular_prefixed_token() {
    let regular = prefixed_tokens();
    for &(token, ..) in PREFIXED_ALIASES {
        let reading = regular.iter().find(|regular| regular.text == token);
        assert_eq!(reading, None);
    }
}

#[test]
fn a_prefix_symbol_alone_is_the_unit_of_that_symbol_or_nothing() {
    let units: Vec<(&str, UnitId)> = SiPrefix::ALL
        .iter()
        .flat_map(|&prefix| symbols_of(prefix))
        .filter_map(|symbol| Some((symbol, unit_of(symbol)?)))
        .collect();
    let expected = [
        ("m", Meter),
        ("d", Day),
        ("h", Hour),
        ("G", Gauss),
        ("T", Tesla),
        ("P", Poise),
        ("R", Roentgen),
    ];
    assert_eq!(units, expected);
    for (symbol, unit) in units {
        assert_eq!(catalog::lookup(unit).canonical_symbol, symbol);
    }
}

#[test]
fn no_prefixed_token_is_a_prefix_symbol() {
    let symbols: BTreeSet<&str> = SiPrefix::ALL
        .iter()
        .flat_map(|&prefix| symbols_of(prefix))
        .collect();
    for token in prefixed_tokens() {
        assert!(!symbols.contains(token.text.as_str()), "{token:?}");
    }
    for (token, ..) in PREFIXED_ALIASES {
        assert!(!symbols.contains(token), "{token}");
    }
}

#[test]
fn no_prefixed_token_has_two_readings() {
    let mut readings: BTreeMap<String, Vec<_>> = BTreeMap::new();
    for token in prefixed_tokens() {
        let reading = (token.prefix, token.unit);
        readings.entry(token.text).or_default().push(reading);
    }
    readings.retain(|_, readings| readings.len() > 1);
    assert_eq!(readings, BTreeMap::new());
}

#[test]
fn only_the_decided_tokens_are_both_a_unit_and_a_prefixed_unit() {
    let units = units_by_token();
    // The prefix is given by name, because `SiPrefix` has no order to sort by.
    let overlaps: BTreeSet<(String, &str, UnitId)> = prefixed_tokens()
        .into_iter()
        .filter(|token| units.contains_key(token.text.as_str()))
        .map(|token| (token.text, token.prefix.name(), token.unit))
        .collect();
    let decided = [
        ("au", "atto", AtomicMassUnit),
        ("kg", "kilo", Gram),
        ("kilogram", "kilo", Gram),
        ("kilogramme", "kilo", Gram),
        ("kilogrammes", "kilo", Gram),
        ("kilograms", "kilo", Gram),
    ];
    let decided = decided.map(|(token, prefix, unit)| (token.to_owned(), prefix, unit));
    assert_eq!(overlaps, BTreeSet::from(decided));
}

#[test]
fn letters_that_differ_only_in_case_mean_different_things() {
    let prefix_of = |letter| {
        SiPrefix::ALL
            .iter()
            .find(|prefix| prefix.symbol() == letter)
    };
    for (letter, unit, prefix) in [
        ("m", Some(Meter), Some(&SiPrefix::Milli)),
        ("M", None, Some(&SiPrefix::Mega)),
        ("g", Some(Gram), None),
        ("G", Some(Gauss), Some(&SiPrefix::Giga)),
        ("t", Some(Tonne), None),
        ("T", Some(Tesla), Some(&SiPrefix::Tera)),
    ] {
        assert_eq!(unit_of(letter), unit, "{letter}");
        assert_eq!(prefix_of(letter), prefix, "{letter}");
    }
}

#[test]
fn no_token_contains_a_character_that_splits_an_expression() {
    let splits = |c: char| c.is_whitespace() || "\u{B7}*/^+-()".contains(c);
    let prefixed = PREFIXED_ALIASES.iter().map(|&(token, ..)| token);
    for token in units_by_token().into_keys().chain(prefixed) {
        assert!(!token.contains(splits), "{token}");
        assert!(!token.is_empty());
    }
}
