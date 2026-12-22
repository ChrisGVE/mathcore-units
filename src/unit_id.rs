//! The vocabulary of named units. A `UnitId` is only a name: compound units such
//! as m/s are written as a `UnitExpression` over these names.

enum_with_all! {
    /// The name of a unit.
    ///
    /// Prefixed units have no name of their own: the kilometre is
    /// [`Meter`](Self::Meter) with the prefix kilo. The kilogram is the
    /// exception, because it is the SI base unit of mass; other multiples are
    /// formed from [`Gram`](Self::Gram).
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
    #[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
    #[non_exhaustive]
    pub enum UnitId {
        // --- SI base, with the two angles ---
        /// Metre, the SI unit of length.
        Meter,
        /// Kilogram, the SI unit of mass.
        Kilogram,
        /// Second, the SI unit of time.
        Second,
        /// Ampere, the SI unit of electric current.
        Ampere,
        /// Kelvin, the SI unit of thermodynamic temperature.
        Kelvin,
        /// Mole, the SI unit of amount of substance.
        Mole,
        /// Candela, the SI unit of luminous intensity.
        Candela,
        /// Radian, the unit of plane angle.
        Radian,
        /// Steradian, the unit of solid angle; dimensionless.
        Steradian,

        // --- SI derived, named ---
        /// Hertz, frequency: s⁻¹.
        Hertz,
        /// Newton, force: kg·m·s⁻².
        Newton,
        /// Pascal, pressure: N·m⁻².
        Pascal,
        /// Joule, energy: N·m.
        Joule,
        /// Watt, power: J·s⁻¹.
        Watt,
        /// Coulomb, electric charge: A·s.
        Coulomb,
        /// Volt, electric potential: W·A⁻¹.
        Volt,
        /// Farad, capacitance: C·V⁻¹.
        Farad,
        /// Ohm, electric resistance: V·A⁻¹.
        Ohm,
        /// Siemens, electric conductance: A·V⁻¹.
        Siemens,
        /// Weber, magnetic flux: V·s.
        Weber,
        /// Tesla, magnetic flux density: Wb·m⁻².
        Tesla,
        /// Henry, inductance: Wb·A⁻¹.
        Henry,
        /// Lumen, luminous flux: cd·sr.
        Lumen,
        /// Lux, illuminance: lm·m⁻².
        Lux,
        /// Becquerel, activity of a radionuclide: s⁻¹.
        Becquerel,
        /// Gray, absorbed dose: J·kg⁻¹.
        Gray,
        /// Sievert, dose equivalent: J·kg⁻¹.
        Sievert,
        /// Katal, catalytic activity: mol·s⁻¹.
        Katal,
        /// Degree Celsius, temperature counted from 273.15 K.
        DegreeCelsius,

        // --- SI-derived, additional ---
        /// Litre, 10⁻³ m³.
        Liter,
        /// Minute of time, 60 s.
        Minute,
        /// Hour, 3600 s.
        Hour,
        /// Day, 86 400 s.
        Day,
        /// Julian year, 365.25 days.
        Year,
        /// Degree of angle, π/180 rad.
        Degree,
        /// Minute of arc, 1/60 of a degree.
        ArcMinute,
        /// Second of arc, 1/3600 of a degree.
        ArcSecond,
        /// Electronvolt, energy: the elementary charge times one volt.
        Electronvolt,
        /// Astronomical unit, 149 597 870 700 m.
        AstronomicalUnit,
        /// Light-year, the distance light travels in a Julian year.
        LightYear,
        /// Parsec, 648 000/π astronomical units.
        Parsec,
        /// Bar, 100 000 Pa.
        Bar,
        /// Torr, 1/760 of an atmosphere.
        Torr,
        /// Standard atmosphere, 101 325 Pa.
        Atmosphere,
        /// Conventional millimetre of mercury, 133.322387415 Pa.
        Mmhg,
        /// Barn, nuclear cross-section: 10⁻²⁸ m².
        Barn,
        /// Jansky, spectral flux density: 10⁻²⁶ W·m⁻²·Hz⁻¹.
        Jansky,
        /// Hectare, 10 000 m².
        Hectare,
        /// Tonne, 1000 kg.
        Tonne,
        /// Watt-hour, energy: 3600 J.
        WattHour,
        /// Ampere-hour, electric charge: 3600 C.
        AmpereHour,
        /// Volt-ampere, apparent power.
        VoltAmpere,
        /// Var, reactive power.
        Var,
        /// Thermochemical calorie, 4.184 J.
        Calorie,
        /// Kilogram-force, 9.80665 N.
        KilogramForce,
        /// International nautical mile, 1852 m.
        NauticalMile,
        /// Knot, one nautical mile per hour.
        Knot,
        /// Kilometre per hour.
        KilometerPerHour,
        /// Revolution, a full turn: 2π rad.
        Revolution,
        /// Revolution per minute.
        RevolutionPerMinute,

        // --- SI-derived, from the CGS heritage ---
        /// Gram, 10⁻³ kg; it takes the prefixes that the kilogram cannot.
        Gram,
        /// Dyne, force: 10⁻⁵ N.
        Dyne,
        /// Erg, energy: 10⁻⁷ J.
        Erg,
        /// Poise, dynamic viscosity: 0.1 Pa·s.
        Poise,
        /// Stokes, kinematic viscosity: 10⁻⁴ m²·s⁻¹.
        Stokes,
        /// Gauss, magnetic flux density: 10⁻⁴ T.
        Gauss,

        // --- Imperial: UK and US customary ---
        /// International foot, 0.3048 m.
        Foot,
        /// International inch, 0.0254 m.
        Inch,
        /// International yard, 0.9144 m.
        Yard,
        /// International mile, 1609.344 m.
        Mile,
        /// Avoirdupois pound, 0.45359237 kg.
        Pound,
        /// Avoirdupois ounce, 1/16 of a pound.
        Ounce,
        /// Slug, the mass that one pound-force accelerates by 1 ft/s².
        Slug,
        /// Grain, 1/7000 of a pound.
        Grain,
        /// UK gallon, 4.54609 L.
        GallonUK,
        /// UK quart, 1/4 of a UK gallon.
        QuartUK,
        /// UK pint, 1/8 of a UK gallon.
        PintUK,
        /// UK fluid ounce, 1/160 of a UK gallon.
        FluidOunceUK,
        /// US gallon, 231 in³.
        GallonUS,
        /// US liquid quart, 1/4 of a US gallon.
        QuartUS,
        /// US liquid pint, 1/8 of a US gallon.
        PintUS,
        /// US fluid ounce, 1/128 of a US gallon.
        FluidOunceUS,
        /// Degree Fahrenheit: 32 °F is 0 °C and 212 °F is 100 °C.
        DegreeFahrenheit,
        /// Degree Rankine, 5/9 K counted from absolute zero.
        DegreeRankine,
        /// Foot-pound, energy: one pound-force over one foot.
        FootPound,
        /// British thermal unit of the International Table, 1055.05585262 J.
        BritishThermalUnit,
        /// Mechanical horsepower, 550 foot-pounds per second.
        Horsepower,
        /// Pound-force, the weight of one pound under standard gravity.
        PoundForce,
        /// Pound-force per square inch.
        PoundPerSquareInch,
        /// 1000 pounds-force per square inch.
        KilopoundPerSquareInch,
        /// Pound-force per square foot.
        PoundPerSquareFoot,
        /// Mile per hour.
        MilePerHour,
        /// International acre, 43 560 ft².
        Acre,

        // --- Radiation ---
        /// Curie, activity of a radionuclide: 3.7 × 10¹⁰ Bq.
        Curie,
        /// Roentgen, exposure to X-rays or gamma rays: 2.58 × 10⁻⁴ C·kg⁻¹.
        Roentgen,

        // --- Commercial mass ---
        /// Metric carat, 200 mg.
        Carat,

        // --- Logarithmic ---
        /// Decibel, a power ratio.
        Decibel,
        /// Decibel relative to one milliwatt, a level of power.
        DecibelMilliwatt,
        /// Decibel relative to one watt, a level of power.
        DecibelWatt,
        /// Decibel relative to 20 μPa, a sound pressure level.
        DecibelSpl,
        /// Neper, the natural logarithm of an amplitude ratio.
        Neper,

        // --- Constants used as units ---
        /// Mass of the Sun.
        SolarMass,
        /// Mass of the Earth.
        EarthMass,
        /// Mass of Jupiter.
        JupiterMass,
        /// Mass of the Moon.
        LunarMass,
        /// Mass of the electron.
        ElectronMass,
        /// Mass of the proton.
        ProtonMass,
        /// Mass of the neutron.
        NeutronMass,
        /// Radius of the Sun.
        SolarRadius,
        /// Nominal equatorial radius of the Earth.
        EarthRadius,
        /// Luminosity of the Sun.
        SolarLuminosity,
        /// Atomic mass unit, or dalton: a twelfth of the mass of a carbon-12
        /// atom.
        AtomicMassUnit,

        // --- Dimensionless ---
        /// Count of things.
        Count,
        /// Percent, 10⁻².
        Percent,
        /// Per mille, 10⁻³.
        PerMille,
        /// Parts per million, 10⁻⁶.
        PartsPerMillion,
        /// Parts per billion, 10⁻⁹.
        PartsPerBillion,
    }
}
