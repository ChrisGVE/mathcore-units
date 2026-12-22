//! The SI decimal prefixes, and the policy that says which of them a unit
//! admits.

enum_with_all! {
    /// An SI decimal prefix, from quecto (10⁻³⁰) to quetta (10³⁰).
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    #[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
    #[non_exhaustive]
    pub enum SiPrefix {
        /// 10⁻³⁰, `q`.
        Quecto,
        /// 10⁻²⁷, `r`.
        Ronto,
        /// 10⁻²⁴, `y`.
        Yocto,
        /// 10⁻²¹, `z`.
        Zepto,
        /// 10⁻¹⁸, `a`.
        Atto,
        /// 10⁻¹⁵, `f`.
        Femto,
        /// 10⁻¹², `p`.
        Pico,
        /// 10⁻⁹, `n`.
        Nano,
        /// 10⁻⁶, `μ`.
        Micro,
        /// 10⁻³, `m`.
        Milli,
        /// 10⁻², `c`.
        Centi,
        /// 10⁻¹, `d`.
        Deci,
        /// 10¹, `da`.
        Deca,
        /// 10², `h`.
        Hecto,
        /// 10³, `k`.
        Kilo,
        /// 10⁶, `M`.
        Mega,
        /// 10⁹, `G`.
        Giga,
        /// 10¹², `T`.
        Tera,
        /// 10¹⁵, `P`.
        Peta,
        /// 10¹⁸, `E`.
        Exa,
        /// 10²¹, `Z`.
        Zetta,
        /// 10²⁴, `Y`.
        Yotta,
        /// 10²⁷, `R`.
        Ronna,
        /// 10³⁰, `Q`.
        Quetta,
    }
}

impl SiPrefix {
    /// The power of ten the prefix stands for: 3 for kilo.
    pub const fn exponent(self) -> i32 {
        match self {
            Self::Quecto => -30,
            Self::Ronto => -27,
            Self::Yocto => -24,
            Self::Zepto => -21,
            Self::Atto => -18,
            Self::Femto => -15,
            Self::Pico => -12,
            Self::Nano => -9,
            Self::Micro => -6,
            Self::Milli => -3,
            Self::Centi => -2,
            Self::Deci => -1,
            Self::Deca => 1,
            Self::Hecto => 2,
            Self::Kilo => 3,
            Self::Mega => 6,
            Self::Giga => 9,
            Self::Tera => 12,
            Self::Peta => 15,
            Self::Exa => 18,
            Self::Zetta => 21,
            Self::Yotta => 24,
            Self::Ronna => 27,
            Self::Quetta => 30,
        }
    }

    /// The symbol, `"k"` for kilo. Micro is the Greek letter mu, U+03BC.
    pub const fn symbol(self) -> &'static str {
        match self {
            Self::Quecto => "q",
            Self::Ronto => "r",
            Self::Yocto => "y",
            Self::Zepto => "z",
            Self::Atto => "a",
            Self::Femto => "f",
            Self::Pico => "p",
            Self::Nano => "n",
            Self::Micro => "\u{3BC}",
            Self::Milli => "m",
            Self::Centi => "c",
            Self::Deci => "d",
            Self::Deca => "da",
            Self::Hecto => "h",
            Self::Kilo => "k",
            Self::Mega => "M",
            Self::Giga => "G",
            Self::Tera => "T",
            Self::Peta => "P",
            Self::Exa => "E",
            Self::Zetta => "Z",
            Self::Yotta => "Y",
            Self::Ronna => "R",
            Self::Quetta => "Q",
        }
    }

    /// The name in lower case, `"kilo"`, as it is written before a unit name.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Quecto => "quecto",
            Self::Ronto => "ronto",
            Self::Yocto => "yocto",
            Self::Zepto => "zepto",
            Self::Atto => "atto",
            Self::Femto => "femto",
            Self::Pico => "pico",
            Self::Nano => "nano",
            Self::Micro => "micro",
            Self::Milli => "milli",
            Self::Centi => "centi",
            Self::Deci => "deci",
            Self::Deca => "deca",
            Self::Hecto => "hecto",
            Self::Kilo => "kilo",
            Self::Mega => "mega",
            Self::Giga => "giga",
            Self::Tera => "tera",
            Self::Peta => "peta",
            Self::Exa => "exa",
            Self::Zetta => "zetta",
            Self::Yotta => "yotta",
            Self::Ronna => "ronna",
            Self::Quetta => "quetta",
        }
    }

    /// Whether the prefix is a power of 1000: all but centi, deci, deca and
    /// hecto.
    pub const fn is_power_of_1000(self) -> bool {
        self.exponent() % 3 == 0
    }
}

/// Which SI prefixes a unit admits.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum PrefixPolicy {
    /// No prefix, as for the hour, the foot and the decibel.
    None,
    /// Every SI prefix, as for the metre: km, cm, nm.
    SiDecimal,
    /// Kilo and above only, for units that are only ever scaled up, such as the
    /// parsec and the tonne: Mpc, kt.
    SiMultiples,
    /// Powers of 1000 only. No unit has this policy; a consumer with a strict
    /// style applies it in place of [`SiDecimal`](Self::SiDecimal).
    SiDecimalRestricted,
}

impl PrefixPolicy {
    /// Whether a unit with this policy takes the prefix.
    pub(crate) const fn admits(self, prefix: SiPrefix) -> bool {
        match self {
            Self::None => false,
            Self::SiDecimal => true,
            Self::SiMultiples => prefix.exponent() >= SiPrefix::Kilo.exponent(),
            Self::SiDecimalRestricted => prefix.is_power_of_1000(),
        }
    }
}
