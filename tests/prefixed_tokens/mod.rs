//! Every token that writes a prefix before a unit, worked out from the catalog
//! and the prefixes alone. The lookup functions are not used here, so that they
//! can be checked against the result.

use mathcore_units::{catalog, PrefixPolicy, SiPrefix, UnitId, UnitSpec};

/// One way to read a token as a prefix and a unit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PrefixedToken {
    pub text: String,
    pub prefix: SiPrefix,
    pub unit: UnitId,
}

/// Whether a unit with this policy takes the prefix.
pub fn admits(policy: PrefixPolicy, prefix: SiPrefix) -> bool {
    match policy {
        PrefixPolicy::None => false,
        PrefixPolicy::SiDecimal => true,
        PrefixPolicy::SiMultiples => prefix.exponent() >= 3,
        other => panic!("no unit has the policy {other:?}"),
    }
}

/// The symbols that write a prefix. Micro has two code points.
pub fn symbols_of(prefix: SiPrefix) -> Vec<&'static str> {
    match prefix {
        SiPrefix::Micro => vec!["\u{3BC}", "\u{B5}"],
        other => vec![other.symbol()],
    }
}

/// The canonical symbol and the aliases of a unit.
pub fn symbols_and_aliases(spec: &UnitSpec) -> impl Iterator<Item = &'static str> {
    std::iter::once(spec.canonical_symbol).chain(spec.aliases.iter().copied())
}

/// Every admitted token: a prefix symbol before a symbol or an alias, and a
/// prefix name before a name. A token with two readings is listed twice.
pub fn prefixed_tokens() -> Vec<PrefixedToken> {
    let mut tokens = Vec::new();
    for spec in catalog::all() {
        for &prefix in SiPrefix::ALL {
            if !admits(spec.applies_prefix, prefix) {
                continue;
            }
            let mut add = |before: &str, after: &str| {
                tokens.push(PrefixedToken {
                    text: format!("{before}{after}"),
                    prefix,
                    unit: spec.id,
                });
            };
            for before in symbols_of(prefix) {
                symbols_and_aliases(spec).for_each(|after| add(before, after));
            }
            spec.names.iter().for_each(|name| add(prefix.name(), name));
        }
    }
    tokens
}
