//! The names of physical and mathematical constants. Only the names live here,
//! so that a unit can refer to a constant whose measured value is kept, with its
//! uncertainty and source, in another crate.

enum_with_all! {
    /// The name of a constant. This crate stores no value for any of them.
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
    #[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
    #[non_exhaustive]
    pub enum ConstantId {
        // --- Fundamental physical, exact ---
        /// Speed of light in vacuum, c.
        SpeedOfLight,
        /// Planck constant, h.
        PlanckConstant,
        /// Reduced Planck constant, ℏ = h / 2π.
        ReducedPlanckConstant,
        /// Elementary charge, e.
        ElementaryCharge,
        /// Boltzmann constant, k_B.
        BoltzmannConstant,
        /// Avogadro number, N_A.
        AvogadroNumber,

        // --- Fundamental physical, measured ---
        /// Newtonian constant of gravitation, G.
        GravitationalConstant,
        /// Fine-structure constant, α.
        FineStructureConstant,
        /// Mass of the electron, m_e.
        ElectronMass,
        /// Mass of the proton, m_p.
        ProtonMass,
        /// Mass of the neutron, m_n.
        NeutronMass,
        /// Charge-to-mass quotient of the electron, e / m_e.
        ElectronChargeToMass,
        /// Vacuum electric permittivity, ε₀.
        VacuumPermittivity,
        /// Vacuum magnetic permeability, μ₀; measured since the SI redefinition
        /// of 2019.
        VacuumPermeability,

        // --- Astronomical ---
        /// Mass of the Sun.
        SolarMass,
        /// Mass of the Earth.
        EarthMass,
        /// Mass of Jupiter.
        JupiterMass,
        /// Mass of the Moon.
        LunarMass,
        /// Radius of the Sun.
        SolarRadius,
        /// Radius of the Earth.
        EarthRadius,
        /// Luminosity of the Sun.
        SolarLuminosity,
        /// Astronomical unit of length, exact by definition.
        AstronomicalUnit,
        /// Light-year, exact by definition.
        LightYear,
        /// Parsec, exact by definition.
        Parsec,

        // --- Mathematical ---
        /// Ratio of a circle's circumference to its diameter, π.
        Pi,
        /// Base of the natural logarithm, e.
        E,
        /// Euler–Mascheroni constant, γ.
        EulerMascheroni,
        /// Golden ratio, φ.
        GoldenRatio,

        // --- Chemical ---
        /// Molar gas constant, R.
        MolarGasConstant,
        /// Faraday constant, F.
        FaradayConstant,
        /// Rydberg constant, R_∞.
        RydbergConstant,
        /// Stefan–Boltzmann constant, σ.
        StefanBoltzmannConstant,

        // --- Nuclear and atomic ---
        /// Atomic mass constant, u: a twelfth of the mass of a carbon-12 atom.
        AtomicMassUnit,
        /// Bohr radius, a₀.
        BohrRadius,
        /// Bohr magneton, μ_B.
        BohrMagneton,
        /// Nuclear magneton, μ_N.
        NuclearMagneton,
        /// Compton wavelength of the electron, λ_C.
        ComptonWavelength,
    }
}
