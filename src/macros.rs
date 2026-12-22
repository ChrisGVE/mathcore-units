//! The private macro that defines an enum together with the slice of all its
//! variants. The enums that consumers enumerate (`BaseDim`, `UnitId`,
//! `ConstantId`, `SiPrefix`) are written with it in their own modules.

/// Defines an enum without data and its `ALL` slice from one list of variants,
/// so that the slice cannot miss a variant.
macro_rules! enum_with_all {
    (
        $(#[$enum_attribute:meta])*
        pub enum $name:ident {
            $(
                $(#[$variant_attribute:meta])*
                $variant:ident,
            )+
        }
    ) => {
        $(#[$enum_attribute])*
        pub enum $name {
            $(
                $(#[$variant_attribute])*
                $variant,
            )+
        }

        impl $name {
            /// Every variant, in declaration order.
            pub const ALL: &'static [Self] = &[$(Self::$variant,)+];
        }
    };
}
