//! Token lookup: which unit, and which SI prefix, a written token stands for.
//!
//! Symbols, names, aliases and prefix policies come from the
//! [`catalog`], prefix symbols and names from [`SiPrefix`]. Only the few tokens
//! that no rule produces are listed here, in [`PREFIXED_ALIASES`].

use crate::{catalog, SiPrefix, UnitId, UnitSpec};

/// The micro sign, U+00B5. It is accepted beside the Greek letter mu, U+03BC,
/// which is the symbol of [`SiPrefix::Micro`].
const MICRO_SIGN: char = '\u{B5}';

/// The tokens that name a prefix and a unit together and do not follow from a
/// prefix and a token of the unit.
///
/// The arcsecond admits no prefix in general, and `as` is the attosecond, so its
/// two prefixed forms are listed here. The kilohm and the megohm are the standard
/// spellings, beside the regular `kiloohm` and `megaohm`.
pub static PREFIXED_ALIASES: &[(&str, SiPrefix, UnitId)] = &[
    ("mas", SiPrefix::Milli, UnitId::ArcSecond),
    ("milliarcsecond", SiPrefix::Milli, UnitId::ArcSecond),
    ("milliarcseconds", SiPrefix::Milli, UnitId::ArcSecond),
    ("\u{3BC}as", SiPrefix::Micro, UnitId::ArcSecond),
    ("\u{B5}as", SiPrefix::Micro, UnitId::ArcSecond),
    ("microarcsecond", SiPrefix::Micro, UnitId::ArcSecond),
    ("microarcseconds", SiPrefix::Micro, UnitId::ArcSecond),
    ("kilohm", SiPrefix::Kilo, UnitId::Ohm),
    ("kilohms", SiPrefix::Kilo, UnitId::Ohm),
    ("megohm", SiPrefix::Mega, UnitId::Ohm),
    ("megohms", SiPrefix::Mega, UnitId::Ohm),
];

/// The unit whose canonical symbol, name or alias is exactly `s`.
///
/// Prefixes are not considered: see [`lookup_with_prefix`]. Upper and lower case
/// are different, and nothing is trimmed.
///
/// ```
/// use mathcore_units::{lookup_alias, UnitId};
///
/// assert_eq!(lookup_alias("T"), Some(UnitId::Tesla));
/// assert_eq!(lookup_alias("t"), Some(UnitId::Tonne));
/// assert_eq!(lookup_alias("metres"), Some(UnitId::Meter));
/// assert_eq!(lookup_alias("km"), None);
/// ```
pub fn lookup_alias(s: &str) -> Option<UnitId> {
    find_unit(|spec| has_symbol(spec, s) || has_name(spec, s))
}

/// The prefix and the unit that `s` stands for.
///
/// The first of these that applies decides:
///
/// 1. `s` is a symbol, name or alias of a unit, as in [`lookup_alias`].
/// 2. `s` is in [`PREFIXED_ALIASES`].
/// 3. `s` is a prefix symbol followed by the symbol or an alias of a unit that
///    admits the prefix: `km`, `kohm`.
/// 4. `s` is a prefix name followed by a name of such a unit: `kilometer`.
///
/// Anything else is not a unit. In particular a prefix does not stand alone, two
/// prefixes do not combine, and a prefix symbol does not go with a spelled name.
/// Micro is written `μ` (U+03BC) or `µ` (U+00B5), never `u`, which is the atomic
/// mass unit.
///
/// # Printing
///
/// The symbol of a prefix followed by the canonical symbol of a unit is read back
/// as the same prefix and unit, with these exceptions:
///
/// - A prefixed arcsecond must be written `mas` or `μas`.
/// - A prefixed atomic mass unit must be written with `Da`, as in `kDa`, because
///   `au` is the astronomical unit.
/// - A kilo-gram, `kg`, is read back as the kilogram without a prefix, which is the
///   same quantity.
///
/// # Example
///
/// ```
/// use mathcore_units::{lookup_with_prefix, SiPrefix, UnitId};
///
/// assert_eq!(lookup_with_prefix("m"), Some((None, UnitId::Meter)));
/// assert_eq!(
///     lookup_with_prefix("km"),
///     Some((Some(SiPrefix::Kilo), UnitId::Meter)),
/// );
/// assert_eq!(
///     lookup_with_prefix("micrometers"),
///     Some((Some(SiPrefix::Micro), UnitId::Meter)),
/// );
/// // The kilogram has its prefix already, and the parts must be of one form.
/// assert_eq!(lookup_with_prefix("kkg"), None);
/// assert_eq!(lookup_with_prefix("kmeter"), None);
/// ```
pub fn lookup_with_prefix(s: &str) -> Option<(Option<SiPrefix>, UnitId)> {
    if let Some(unit) = lookup_alias(s) {
        return Some((None, unit));
    }
    if let Some(&(_, prefix, unit)) = PREFIXED_ALIASES.iter().find(|(token, ..)| *token == s) {
        return Some((Some(prefix), unit));
    }
    // At most one prefix gives a reading, so the order of the prefixes does not
    // matter: `dam` is no deci, because `am` is no symbol or alias.
    SiPrefix::ALL
        .iter()
        .find_map(|&prefix| Some((Some(prefix), unit_after_prefix(prefix, s)?)))
}

/// The unit in a token that starts with the symbol or the name of `prefix`.
fn unit_after_prefix(prefix: SiPrefix, s: &str) -> Option<UnitId> {
    let after_symbol = strip_prefix_symbol(prefix, s);
    let after_name = s.strip_prefix(prefix.name());
    find_unit(|spec| {
        spec.applies_prefix.admits(prefix)
            && (after_symbol.is_some_and(|rest| has_symbol(spec, rest))
                || after_name.is_some_and(|rest| has_name(spec, rest)))
    })
}

/// What follows the symbol of `prefix` in `s`.
fn strip_prefix_symbol(prefix: SiPrefix, s: &str) -> Option<&str> {
    match prefix {
        SiPrefix::Micro => s
            .strip_prefix(prefix.symbol())
            .or_else(|| s.strip_prefix(MICRO_SIGN)),
        _ => s.strip_prefix(prefix.symbol()),
    }
}

/// The unit whose catalog entry fulfils the condition. No two units share a
/// token, so the first is the only one.
fn find_unit(condition: impl Fn(&UnitSpec) -> bool) -> Option<UnitId> {
    catalog::all()
        .iter()
        .find(|spec| condition(spec))
        .map(|spec| spec.id)
}

/// Whether `token` is the canonical symbol or an alias of the unit.
fn has_symbol(spec: &UnitSpec, token: &str) -> bool {
    spec.canonical_symbol == token || spec.aliases.contains(&token)
}

/// Whether `token` is a name of the unit.
fn has_name(spec: &UnitSpec, token: &str) -> bool {
    spec.names.contains(&token)
}
