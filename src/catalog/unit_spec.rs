//! `UnitSpec`, the catalog entry of one unit. The entries themselves are in the
//! neighbouring files, one per group of units.

use crate::{BaseDim, Conversion, Dimension, PrefixPolicy, System, UnitId};

/// Everything the catalog knows about one unit.
///
/// Every field is constant data, so the catalog is a `static` table. Entries come
/// from [`catalog::lookup`](crate::catalog::lookup) and
/// [`catalog::all`](crate::catalog::all).
#[derive(Debug, Clone, Copy)]
#[non_exhaustive]
pub struct UnitSpec {
    /// The unit this entry describes.
    pub id: UnitId,
    /// The non-zero exponents of the unit's dimension, in the order of
    /// [`BaseDim`]. [`dimension()`](Self::dimension()) gives the owned form.
    pub dimension: &'static [(BaseDim, i32)],
    /// The system the unit belongs to.
    pub system: System,
    /// The symbol the unit is printed with, such as `"kg"`.
    pub canonical_symbol: &'static str,
    /// The unit spelled out, singular and plural, with `_` for a space. The first
    /// is the display name.
    pub names: &'static [&'static str],
    /// Symbols accepted beside the canonical one, which is not repeated here.
    pub aliases: &'static [&'static str],
    /// How a value in the unit converts to the canonical SI unit.
    pub conversion: Conversion,
    /// Which SI prefixes the unit admits.
    pub applies_prefix: PrefixPolicy,
    /// The units whose powers multiply to this one, up to a constant factor: the
    /// watt is `[(Joule, 1), (Second, -1)]`. Empty for a unit that is not defined
    /// as such a product.
    ///
    /// The factor is the unit's own scale divided by the product of the scales of
    /// its parts. It is 1 for the SI derived units but not for every unit, and
    /// output that shows the composition must show it when it is not 1.
    pub composition: &'static [(UnitId, i32)],
}

impl UnitSpec {
    /// The dimension of the unit, as an owned value.
    ///
    /// ```
    /// use mathcore_units::{catalog, BaseDim, UnitId};
    ///
    /// let hertz = catalog::lookup(UnitId::Hertz).dimension();
    /// assert_eq!(hertz.exponent(BaseDim::Time), -1);
    /// ```
    pub fn dimension(&self) -> Dimension {
        Dimension::from_exponents(self.dimension.iter().copied())
    }

    /// The first of the unit's names. For human output, replace `_` with a space.
    pub fn display_name(&self) -> &'static str {
        self.names[0]
    }
}
