//! The unit systems a unit can belong to. The system steers which units are
//! preferred for display; it is not a dimension.

/// The system a unit belongs to.
///
/// Units of the same dimension convert into each other across systems.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[non_exhaustive]
pub enum System {
    /// The International System, including the units derived from it by a fixed
    /// factor: gram, dyne, erg, gauss, bar, torr, electronvolt, parsec.
    SI,
    /// UK and US customary units. Volumes that differ between the two countries
    /// are separate units.
    Imperial,
    /// No system: dimensionless ratios and counts.
    None,
}
