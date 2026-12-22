//! Compound units as a small expression tree whose leaves are named units with
//! an optional prefix, or exact numbers. The tree records structure only; what an
//! expression evaluates to is left to the crates built on this one.

use alloc::boxed::Box;

use crate::{Scale, SiPrefix, UnitId};

/// A unit written as an expression, such as m/s or W/(m²·K⁴).
///
/// ```
/// use mathcore_units::{BinaryOp, UnitExpression, UnitId};
///
/// let metre_per_second = UnitExpression::Binary {
///     op: BinaryOp::Div,
///     left: Box::new(UnitExpression::Atom { id: UnitId::Meter, prefix: None }),
///     right: Box::new(UnitExpression::Atom { id: UnitId::Second, prefix: None }),
/// };
/// ```
///
/// The type checks form, not sense: it can hold a prefix that the unit does not
/// admit.
///
/// With the `serde` feature an expression is an object with the name of the
/// variant and its content: `{"kind": "Atom", "value": {"id": "Meter"}}`. Reading
/// refuses unknown and repeated fields.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(
    feature = "serde",
    serde(tag = "kind", content = "value", deny_unknown_fields)
)]
pub enum UnitExpression {
    /// A named unit.
    Atom {
        /// The unit.
        id: UnitId,
        /// The prefix in front of it.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        prefix: Option<SiPrefix>,
    },
    /// A number: a factor or an exponent.
    Literal(Scale),
    /// An operator with two operands.
    Binary {
        /// The operator.
        op: BinaryOp,
        /// The operand on the left.
        left: Box<UnitExpression>,
        /// The operand on the right.
        right: Box<UnitExpression>,
    },
    /// An operator with one operand.
    Unary {
        /// The operator.
        op: UnaryOp,
        /// The operand.
        child: Box<UnitExpression>,
    },
    /// A logarithm or exponential written out inside a unit expression.
    ///
    /// The named logarithmic units are not written with it: dBm is the atom
    /// [`DecibelMilliwatt`](UnitId::DecibelMilliwatt).
    Log {
        /// The function.
        op: LogOp,
        /// What the function is applied to.
        argument: Box<UnitExpression>,
        /// When present, the argument is divided by exactly one of this unit
        /// before the function is applied.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        reference: Option<UnitId>,
    },
}

/// An operator with two operands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum BinaryOp {
    /// Product.
    Mul,
    /// Quotient.
    Div,
    /// Power.
    Pow,
    /// Unification of the dimensions of a sum: m + m is m, not 2 m.
    Add,
    /// Unification of the dimensions of a difference: m − m is m, not 0.
    Sub,
}

/// An operator with one operand.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum UnaryOp {
    /// The unit of a negated quantity, unified like [`Add`](BinaryOp::Add).
    Neg,
    /// Reciprocal.
    Inv,
}

/// A logarithm or the exponential.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum LogOp {
    /// Logarithm to base 10.
    Log10,
    /// Logarithm to base 2.
    Log2,
    /// Natural logarithm.
    Ln,
    /// Exponential function.
    Exp,
}
