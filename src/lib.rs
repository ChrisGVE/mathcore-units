//! Unit and dimension vocabulary for computer algebra: the names of units,
//! prefixes and physical constants, the dimensions they have, and the exact
//! numbers that convert them.
//!
//! The crate holds data and types only. It multiplies no units and converts no
//! values; those operations belong to the crates built on it. What is known about
//! each unit is in the [`catalog`], and [`lookup_with_prefix`] finds the unit and the
//! prefix that a token such as `km` stands for.
//!
//! # Example
//!
//! ```
//! use mathcore_units::{BaseDim, Dimension};
//!
//! let acceleration = Dimension::from_exponents([(BaseDim::Length, 1), (BaseDim::Time, -2)]);
//! assert_eq!(acceleration.exponent(BaseDim::Time), -2);
//! assert_eq!(acceleration.exponent(BaseDim::Mass), 0);
//! ```
//!
//! ```
//! use mathcore_units::{catalog, lookup_with_prefix, SiPrefix, UnitId};
//!
//! let (prefix, unit) = lookup_with_prefix("MPa").expect("a unit with a prefix");
//! assert_eq!(prefix, Some(SiPrefix::Mega));
//! assert_eq!(unit, UnitId::Pascal);
//! assert_eq!(catalog::lookup(unit).display_name(), "pascal");
//! ```
//!
//! # Features
//!
//! - `std` (default) is passed on to the dependencies. The crate itself needs
//!   only `alloc`, so it builds for targets without the standard library when
//!   default features are off.
//! - `serde` gives every type that is exchanged a stable wire format.

#![no_std]
#![forbid(unsafe_code)]
#![warn(missing_docs)]

extern crate alloc;

#[macro_use]
mod macros;

pub mod catalog;

mod alias;
mod constant_id;
mod conversion;
mod dimension;
mod prefix;
mod scale;
mod system;
mod unit_expression;
mod unit_id;

pub use alias::{lookup_alias, lookup_with_prefix, PREFIXED_ALIASES};
pub use catalog::unit_spec::UnitSpec;
pub use constant_id::ConstantId;
pub use conversion::{Conversion, LogBase, LogQuantity};
pub use dimension::{BaseDim, Dimension};
pub use prefix::{PrefixPolicy, SiPrefix};
pub use scale::{Scale, StaticScale};
pub use system::System;
pub use unit_expression::{BinaryOp, LogOp, UnaryOp, UnitExpression};
pub use unit_id::UnitId;

/// The arbitrary-precision rational number inside a [`Scale`], from the
/// `num-rational` crate.
pub use num_rational::BigRational;

/// Runs the examples of the README as tests.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeExamples;
