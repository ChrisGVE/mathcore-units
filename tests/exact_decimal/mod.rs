//! Exact numbers for expected values, written as a definition prints them.

use mathcore_units::BigRational;

/// The exact value of a decimal number such as `0.3048` or `1.602176634e-19`.
pub fn exact(text: &str) -> BigRational {
    let (digits, exponent) = text.split_once('e').unwrap_or((text, "0"));
    let (whole, fraction) = digits.split_once('.').unwrap_or((digits, ""));
    let exponent: i32 = exponent.parse().expect("the exponent is an integer");
    let decimals = i32::try_from(fraction.len()).expect("the number is short");
    integer(&format!("{whole}{fraction}")) * integer("10").pow(exponent - decimals)
}

fn integer(digits: &str) -> BigRational {
    digits.parse().expect("the digits form an integer")
}
