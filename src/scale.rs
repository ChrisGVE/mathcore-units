//! Exact numbers for conversion factors, in two forms with the same meaning.
//! `StaticScale` is constant data and holds the factors of the unit entries;
//! `Scale` has arbitrary precision and is the form to compute with and to
//! exchange. A power of π is kept apart in both, because a degree is π/180 rad
//! and rounding π would stop 180° from being exactly π.

use num_rational::BigRational;

/// An exact constant number: (num / den) · 10^exp10 · π^pi.
///
/// Every value has exactly one representation, its normal form, so equality
/// compares values. In normal form `den` is positive, `num` and `den` have no
/// common factor, `den` is divisible by neither 2 nor 5, and `num` is not
/// divisible by 10. Zero is 0/1 with both exponents 0.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StaticScale {
    num: i128,
    den: i128,
    exp10: i32,
    pi: i32,
}

impl StaticScale {
    /// The number (num / den) · 10^exp10 · π^pi, brought to normal form.
    ///
    /// ```
    /// use mathcore_units::StaticScale;
    ///
    /// const HALF: StaticScale = StaticScale::new(1, 2, 0, 0);
    /// assert_eq!((HALF.num(), HALF.den(), HALF.exp10()), (5, 1, -1));
    /// ```
    ///
    /// # Panics
    ///
    /// Panics if `den` is 0, or if a field of the normal form does not fit its
    /// type. In a constant, the panic is a compile error:
    ///
    /// ```compile_fail,E0080
    /// use mathcore_units::StaticScale;
    ///
    /// const UNDEFINED: StaticScale = StaticScale::new(1, 0, 0, 0);
    /// ```
    pub const fn new(num: i128, den: i128, exp10: i32, pi: i32) -> Self {
        assert!(den != 0, "the denominator of a scale is zero");
        if num == 0 {
            return Self {
                num: 0,
                den: 1,
                exp10: 0,
                pi: 0,
            };
        }

        // Magnitudes are unsigned because that of `i128::MIN` is not an `i128`.
        let num_factors = Factors::of(num.unsigned_abs());
        let den_factors = Factors::of(den.unsigned_abs());
        let common = greatest_common_divisor(num_factors.rest, den_factors.rest);

        // The powers of 2 and 5 of the whole fraction. As many pairs as possible
        // become powers of ten. What is left over is a power of 2 or of 5, never
        // both, and belongs to the numerator. All steps before that one make the
        // numbers smaller, so an overflow means that the normal form itself does
        // not fit.
        let twos = num_factors.twos - den_factors.twos;
        let fives = num_factors.fives - den_factors.fives;
        let tens = if twos < fives { twos } else { fives };
        let magnitude = times_power(num_factors.rest / common, 2, twos - tens);
        let magnitude = times_power(magnitude, 5, fives - tens);

        Self {
            num: with_sign(magnitude, (num < 0) != (den < 0)),
            den: with_sign(den_factors.rest / common, false),
            exp10: shifted_exponent(exp10, tens),
            pi,
        }
    }

    /// The numerator, which carries the sign.
    pub const fn num(&self) -> i128 {
        self.num
    }

    /// The denominator, always positive.
    pub const fn den(&self) -> i128 {
        self.den
    }

    /// The power of ten.
    pub const fn exp10(&self) -> i32 {
        self.exp10
    }

    /// The power of π.
    pub const fn pi(&self) -> i32 {
        self.pi
    }
}

/// A positive integer split into 2^twos · 5^fives · rest.
struct Factors {
    twos: i32,
    fives: i32,
    rest: u128,
}

impl Factors {
    const fn of(positive: u128) -> Self {
        let mut factors = Self {
            twos: 0,
            fives: 0,
            rest: positive,
        };
        while factors.rest % 2 == 0 {
            factors.rest /= 2;
            factors.twos += 1;
        }
        while factors.rest % 5 == 0 {
            factors.rest /= 5;
            factors.fives += 1;
        }
        factors
    }
}

/// The greatest common divisor of two positive integers, by Euclid's algorithm.
const fn greatest_common_divisor(a: u128, b: u128) -> u128 {
    let (mut larger, mut smaller) = (a, b);
    while smaller != 0 {
        (larger, smaller) = (smaller, larger % smaller);
    }
    larger
}

/// `value` · `base`^`exponent`, for an exponent that is not negative.
const fn times_power(value: u128, base: u128, exponent: i32) -> u128 {
    let mut product = value;
    let mut remaining = exponent;
    while remaining > 0 {
        product = product
            .checked_mul(base)
            .expect("the numerator of a scale does not fit in an i128");
        remaining -= 1;
    }
    product
}

/// The signed integer with this magnitude and sign.
const fn with_sign(magnitude: u128, negative: bool) -> i128 {
    let signed = if negative {
        0_i128.checked_sub_unsigned(magnitude)
    } else {
        0_i128.checked_add_unsigned(magnitude)
    };
    signed.expect("the numerator of a scale does not fit in an i128")
}

/// The power of ten after `tens` more factors of ten were moved into it.
const fn shifted_exponent(exp10: i32, tens: i32) -> i32 {
    exp10
        .checked_add(tens)
        .expect("the power of ten of a scale does not fit in an i32")
}

/// An exact number of arbitrary precision: ratio · π^pi.
///
/// With the `serde` feature it is an object with the ratio as a string in lowest
/// terms, and the power of π when it is not zero: `{"ratio": "1/180", "pi": 1}`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Scale {
    ratio: BigRational,
    pi: i32,
}

impl Scale {
    /// The number ratio · π^pi, with the ratio in lowest terms. A ratio of zero
    /// makes `pi` zero too, so that equality compares values.
    ///
    /// # Panics
    ///
    /// Panics if the denominator of `ratio` is zero, which only
    /// `BigRational::new_raw` can produce.
    pub fn new(ratio: BigRational, pi: i32) -> Self {
        let ratio = ratio.reduced();
        let pi = if ratio == BigRational::default() {
            0
        } else {
            pi
        };
        Self { ratio, pi }
    }

    /// The rational factor, in lowest terms with a positive denominator.
    pub fn ratio(&self) -> &BigRational {
        &self.ratio
    }

    /// The power of π.
    pub fn pi(&self) -> i32 {
        self.pi
    }
}

/// Exact. The power of ten is written out, so the size of the result grows with
/// `exp10`.
impl From<StaticScale> for Scale {
    fn from(scale: StaticScale) -> Self {
        let fraction = BigRational::new(scale.num.into(), scale.den.into());
        let ten = BigRational::from_integer(10.into());
        Self::new(fraction * ten.pow(scale.exp10), scale.pi)
    }
}

/// The wire format of `Scale`.
#[cfg(feature = "serde")]
mod wire {
    use super::{BigRational, Scale};
    use alloc::string::{String, ToString};
    use core::fmt;
    use serde::de::value::MapAccessDeserializer;
    use serde::de::{Deserialize, Deserializer, Error, MapAccess, Unexpected, Visitor};
    use serde::ser::{Serialize, Serializer};

    /// The object as it is written.
    #[derive(serde::Serialize, serde::Deserialize)]
    #[serde(rename = "Scale", deny_unknown_fields)]
    struct ScaleObject {
        ratio: String,
        #[serde(default, skip_serializing_if = "is_zero")]
        pi: i32,
    }

    fn is_zero(pi: &i32) -> bool {
        *pi == 0
    }

    impl Serialize for Scale {
        fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
            let object = ScaleObject {
                ratio: self.ratio.to_string(),
                pi: self.pi,
            };
            object.serialize(serializer)
        }
    }

    impl<'de> Deserialize<'de> for Scale {
        fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
            deserializer.deserialize_map(ScaleVisitor)
        }
    }

    /// Accepts an object only. The derived reader of `ScaleObject` alone would
    /// accept an array of its fields as well.
    struct ScaleVisitor;

    impl<'de> Visitor<'de> for ScaleVisitor {
        type Value = Scale;

        fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
            formatter.write_str("an object with a `ratio` and an optional `pi`")
        }

        fn visit_map<A: MapAccess<'de>>(self, map: A) -> Result<Scale, A::Error> {
            let object = ScaleObject::deserialize(MapAccessDeserializer::new(map))?;
            Ok(Scale::new(parse_ratio(&object.ratio)?, object.pi))
        }
    }

    fn parse_ratio<E: Error>(text: &str) -> Result<BigRational, E> {
        if !has_ratio_form(text) {
            return Err(E::invalid_value(
                Unexpected::Str(text),
                &"a ratio of the form `-?[0-9]+(/[0-9]+)?`",
            ));
        }
        // After the check above, the only error left is a zero denominator.
        text.parse().map_err(E::custom)
    }

    /// Whether `text` matches `-?[0-9]+(/[0-9]+)?`. The integer parser alone would
    /// also accept a plus sign, underscores and a sign on the denominator.
    fn has_ratio_form(text: &str) -> bool {
        let unsigned = text.strip_prefix('-').unwrap_or(text);
        let (numerator, denominator) = unsigned.split_once('/').unwrap_or((unsigned, "1"));
        is_decimal(numerator) && is_decimal(denominator)
    }

    fn is_decimal(text: &str) -> bool {
        !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_digit())
    }
}
