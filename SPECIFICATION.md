# mathcore-units — Specification

**Version:** draft-3 (2026-12-22)
**Status:** scope accepted 2026-12-22; under audit, pre-freeze
**Target release:** v0.1.0
**Crate kind:** data-only (types + catalog + aliases; no algebra logic)

This document specifies the authoritative contract for `mathcore-units`.
Once accepted, the types, enum tag names, and wire format described
here are frozen for the v0.x series. Additions (new UnitId variants,
new aliases, new ConstantId variants) are permitted in minor versions;
removals or renames require a major version bump coordinated with
thales.

The sibling documents `mathcore-unitalg/SPECIFICATION.md` and
`mathcore-constants/SPECIFICATION.md` build on the types defined here.
Neither is in scope for this document.

---

## 1. Scope and non-goals

### 1.1 In scope

- The `Dimension` type (sparse map of base dimensions to exponents).
- The `UnitId` enum — closed, stable vocabulary of named unit atoms.
- The `System` enum — SI, Imperial, None. (MKS, CGS, Natural, Planck
  are NOT separate Systems in v0.1.0; their still-relevant units live
  inside SI as ordinary SI-derived legacy entries.)
- The `UnitSpec` static catalog entry — per-unit metadata and
  conversion-to-canonical-SI specification.
- The `UnitExpression` structural type — restricted mini-AST for unit
  arithmetic, with enum-valued leaves and a closed operator set.
- The `ConstantId` enum — ID-only, paired with values in
  mathcore-constants.
- The `Conversion` enum — Linear, Affine, Logarithmic, FromConstant.
- The composition of composed units: which units each one is a product
  of (`eV` = e·V, `W` = J/s).
- The exact number types `Scale` and `StaticScale`.
- Alias lookup tables mapping parsed symbols to canonical `UnitId`.
- Prefix tables (SI decimal prefixes, binary prefixes).
- Vocabulary audit rules that guarantee zero ambiguity.
- Serde-capable wire format for every public type (opt-in feature).

### 1.2 Out of scope

- Unit arithmetic operations (`mul`, `div`, `pow`, `convert`, `factor`,
  `expand`, dimension check, system selection) — live in `unitalg`.
- Numeric values for constants — live in `mathcore-constants`.
- Parser integration — mathlex consumes these types via annotation
  and tokenizer but does not own them.
- Arc<Expr> interop — mathcore-units types never touch Arc<Expr>;
  thales's Rule 1 is respected by keeping unit data in a parallel
  type space.
- Currency units — rejected per session 8 (non-constant conversion
  rates).
- Infotech units (`bit`, `byte`, `flops`, `ips`, `MTBF`, `dB` for
  digital comms) — rejected per session 14 (adds noise without CAS
  value; any CS graduate performs these without a CAS).

---

## 2. Types

### 2.1 `BaseDim` — base dimension enum

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum BaseDim {
    Length,        // L, SI: meter
    Mass,          // M, SI: kilogram
    Time,          // T, SI: second
    Current,       // I, SI: ampere
    Temperature,   // Θ, SI: kelvin
    Amount,        // N, SI: mole
    Luminosity,    // J, SI: candela
    Angle,         // plane angle, SI: radian (dimensionless in strict SI, first-class here)
}
```

**Rationale for 8 base dimensions:** the seven SI base dimensions plus
plane angle. Angle as first-class enforces the `sin(x)` / `exp(x)`
consistency rule (argument must be dimensionless or angle). Solid angle
(steradian) is NOT a base dimension — its definition depends on the
embedding space (area/r² in 3D Euclidean, different in other spaces),
while plane angle (arc/radius) is universal. Steradian is treated as a
dimensionless named unit in the catalog.

**Extensibility:** adding a new BaseDim variant is a breaking wire-format
change. Additions only justified by broad mathematical coverage. The
enum is treated as closed for v0.x.

### 2.2 `Dimension` — exponent map

```rust
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash)]
// serde: Serialize derived (transparent); Deserialize via from_exponents
pub struct Dimension(BTreeMap<BaseDim, i32>);

impl Dimension {
    pub fn from_exponents(e: impl IntoIterator<Item = (BaseDim, i32)>) -> Self;
    pub fn exponent(&self, base: BaseDim) -> i32;      // 0 when absent
    pub fn iter(&self) -> impl Iterator<Item = (BaseDim, i32)> + '_;
    pub fn is_dimensionless(&self) -> bool;
}
```

Zero-exponent entries are never stored. The map is private so that this
cannot be violated from outside: `from_exponents` adds up repeated bases and
drops zeros, and deserialization goes through it. Two `Dimension`s are
equal iff their maps are equal. Dimensionless is an empty map.

**Arithmetic (convenience, spec-level):**
- Multiplication of dimensions: add exponents per base.
- Division: subtract exponents.
- Power: scale exponents.

These operations live in `unitalg`, but the type must support the
necessary trait bounds for their implementation (`Clone`, `Eq`,
iteration).

**Wire format:**
```json
{"Length": 1, "Time": -2}
```
Omitted keys have exponent 0. Empty object = dimensionless.

### 2.3 `System` — preferred-unit system

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[non_exhaustive]
pub enum System {
    SI,          // meter-kilogram-second; includes SI-derived legacy units
                 //  (Gram, Dyne, Erg, Gauss, Poise, Stokes, bar, torr, atmosphere,
                 //  astronomical units, eV, etc.)
    Imperial,    // UK default; US customary variants exposed as explicit UnitIds
    None,        // system-neutral (dimensionless, counts)
}
```

The `System` tag on a unit controls display preference and
conversion-factor selection. It is not a separate dimension; units of
the same dimension across systems convert via Linear / Affine /
FromConstant conversion.

**Scope decision (v0.1.0):** only three systems. MKS dropped as
pre-SI redundant. CGS dropped as a system; its still-relevant units
(Gauss, Erg, Dyne, Poise, Stokes) live inside SI with explicit scale
factors — treated as conventional legacy aliases the way bar, torr, and
mmHg are. CGS's obsolete EM variants (StatVolt, StatCoulomb, Oersted,
Maxwell, abampere/abvolt) are dropped entirely.

**Natural and Planck conventions** are not separate Systems. The only
practical-use "natural" unit is `eV`, which ships as an SI-derived
energy unit with exact scale factor (2019 SI redefinition). Planck
units (Planck length, time, mass) are deferred to a future catalog
addition.

**Astronomy units** (AU, lightyear, parsec) are ordinary SI-derived
length units with large scale factors (exact modern definitions: IAU
2012 AU, c · Julian year for ly). No special treatment — same category
as km or nm.

**Imperial UK default:** "Imperial" refers to the UK system
post-1824. Length and mass units (Foot, Inch, Yard, Mile, Pound,
Ounce) are identical UK/US post-1959 international agreement, single
UnitId each. Volume units differ (UK gallon = 4.546 L, US gallon =
3.785 L): UK variant is the default UnitId (`Gallon`, `Pint`, `Quart`,
`FluidOunce`); US variants are explicit (`GallonUS`, `PintUS`,
`QuartUS`, `FluidOunceUS`).

### 2.4 `UnitId` — vocabulary enum

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[non_exhaustive]
pub enum UnitId {
    // --- SI base ---
    Meter, Kilogram, Second, Ampere, Kelvin, Mole, Candela,
    Radian, Steradian,

    // --- SI derived (named) ---
    Hertz, Newton, Pascal, Joule, Watt, Coulomb, Volt, Farad, Ohm,
    Siemens, Weber, Tesla, Henry, Lumen, Lux, Becquerel, Gray, Sievert,
    Katal, DegreeCelsius,

    // --- SI-derived additional ---
    Liter,           // 10^-3 m³
    Minute, Hour, Day, Year,           // conventional time
    Degree, ArcMinute, ArcSecond,      // plane angle
    Electronvolt,                       // energy; exact factor since 2019 SI redefinition
    AstronomicalUnit, LightYear, Parsec,  // exact by definition
    Bar, Torr, Atmosphere, Mmhg,       // pressure (conventional)
    Barn,                               // nuclear cross-section (10^-28 m²)
    Jansky,                             // radio astronomy flux density
    Hectare,                            // area
    Tonne,                              // 1000 kg
    WattHour, AmpereHour, VoltAmpere,   // electrical engineering
    Calorie,                            // thermochemical, 4.184 J
    KilogramForce,                      // standard gravity, exact
    Knot,                               // nautical mile per hour

    // --- SI-derived legacy (from CGS heritage, still in active use) ---
    Gram,                               // 10⁻³ kg; prefix target for sub-kg masses (mg, μg, ng)
    Dyne, Erg,                          // force, energy — astrophysics/older literature
    Poise, Stokes,                      // dynamic, kinematic viscosity — rheology/petroleum
    Gauss,                              // magnetic flux density — astrophysics pulsar/stellar fields

    // --- Imperial (UK default; US variants below) ---
    Foot, Inch, Yard, Mile, NauticalMile,       // UK = US, post-1959 agreement
    Pound, Ounce, Slug, Grain,                   // UK = US, post-1959 agreement
    Gallon, Quart, Pint, FluidOunce,             // UK (Gallon = 4.546 L)
    GallonUS, QuartUS, PintUS, FluidOunceUS,     // US customary (GallonUS = 3.785 L)
    DegreeFahrenheit, DegreeRankine,
    FootPound, BritishThermalUnit, Horsepower,
    PoundForce, PoundPerSquareInch, MilePerHour,

    // --- Radiation (specialty) ---
    Curie,                              // activity (obsolete Bq variant, still in historical data)
    Roentgen,                           // exposure (X-ray / gamma in air)
    // Rad (absorbed dose) and Rem (dose equivalent) dropped — obsolete;
    // Gray (Gy) and Sievert (Sv) cover the same quantities, and `rad`
    // alias would collide with Radian.

    // --- Mass (commercial / specialty) ---
    Carat,                              // 200 mg exactly (metric carat, ISO)

    // --- Logarithmic family ---
    Decibel,                            // dimensionless ratio (10 log10)
    DecibelMilliwatt,                   // dB ref 1 mW → power
    DecibelWatt,                        // dB ref 1 W → power
    DecibelSpl,                         // dB ref 20 μPa → sound pressure
    Neper,                              // natural-log ratio (ln)

    // --- Constants-used-as-units (for quantities expressed as "1.5 M_sun") ---
    SolarMass, EarthMass, JupiterMass, LunarMass,
    ElectronMass, ProtonMass, NeutronMass,
    SolarRadius, EarthRadius,
    SolarLuminosity,
    AtomicMassUnit,                     // u

    // --- None / dimensionless ---
    Count,                              // pure counting unit
    Percent, PerMille, PartsPerMillion, PartsPerBillion,
}
```

**Closure policy:** `UnitId` is closed for v0.x. Adding a variant is a
minor version bump. This is non-breaking because the enum is
`#[non_exhaustive]`: a `match` in another crate must have a wildcard arm.
The same holds for every enum marked so in this document. `BaseDim`,
`UnitExpression`, `BinaryOp`, `UnaryOp` and `LogOp` are deliberately not
marked: consumers must handle every case, and adding one is breaking.
Renaming or removing a variant is a major version bump.

**Naming policy:** CamelCase, English, mathematician-physicist
convention. Avoid abbreviated variant names; abbreviations live in
aliases (§ 6).

### 2.5 `UnitSpec` — static catalog entry

```rust
#[derive(Debug)]
#[non_exhaustive]
pub struct UnitSpec {
    pub id: UnitId,
    pub dimension: &'static [(BaseDim, i32)],    // sorted by BaseDim, no zeros
    pub system: System,
    pub canonical_symbol: &'static str,          // e.g. "m", "kg", "N"
    pub display_name: &'static str,              // e.g. "meter", "newton"
    pub aliases: &'static [&'static str],        // e.g. ["metre", "meters"]
    pub conversion: Conversion,                  // to canonical SI
    pub applies_prefix: PrefixPolicy,
    pub composition: &'static [(UnitId, i32)],   // empty unless composed (§ 2.5.1)
}

impl UnitSpec {
    pub fn dimension(&self) -> Dimension;        // owned form of the slice
}
```

Every field is constant data, so the whole catalog is a `static` table
with or without `std`.

**Not serde.** Static catalog entries are Rust-resident; consumers
query via `catalog::lookup(UnitId) -> &'static UnitSpec`.

#### 2.5.1 Composed units

A **composed unit** is a named unit defined as a product of powers of
other named units: the newton is kg·m·s⁻², the watt J·s⁻¹, the
electronvolt e·V. `composition` records that product, one step deep and in
the terms of the unit's own definition, so that a consumer can show
`W = J/s` and not only `W = kg·m²·s⁻³`. Units that are not products of
others (base units, and plain multiples such as the bar or the foot) have an
empty `composition`.

A composed unit equals `k · Π idᵉ` over its composition. The factor `k`
is not stored, because it follows from the scales: the unit's scale divided
by the product of the scales of its parts. For SI derived units k = 1. For
the electronvolt, composed of C·V, k is the elementary charge in coulombs,
1.602176634 × 10⁻¹⁹.

Rules, tested in CI:

1. The composition's dimension equals the unit's own `dimension`.
2. Every part and the unit itself have a `Conversion::Linear`.
3. The composition graph has no cycle: following it always ends at units
   with an empty composition.
4. Each `UnitId` appears at most once per composition, with a non-zero
   exponent.

Anonymous compounds (`m/s`, `W/(m²·K⁴)`) are not catalog entries. They are
written as a `UnitExpression` (§ 2.8).

### 2.6 `Conversion` — conversion-to-canonical-SI

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Conversion {
    /// Linear: x_si = scale · x_unit
    Linear { scale: StaticScale },
    /// Affine: x_si = scale · x_unit + offset   (e.g. Celsius, Fahrenheit)
    Affine { scale: StaticScale, offset: StaticScale },
    /// Logarithmic:
    ///     x_si = reference_unit_value · reference_scale · base^(x_unit / factor)
    /// where `reference_unit_value` is the canonical-SI value of the
    /// referenced unit (1.0 when reference is None, meaning dimensionless),
    /// `reference_scale` scales the reference (1 for dBW, 10⁻³ for dBm,
    /// 2×10⁻⁵ for dB SPL), and `factor` is 10 for power-dB or 20 for
    /// amplitude-dB.
    Logarithmic {
        reference: Option<UnitId>,  // None = dimensionless (plain dB, Neper)
        reference_scale: StaticScale,  // factor on the reference (1 for dBW, 1e-3 for dBm, 2e-5 for dB SPL)
        base: LogBase,              // base of the logarithm (Ten / E / Two)
        factor: i32,                // 10 for power-dB, 20 for amplitude-dB
    },
    /// Scale equals a constant's value (e.g. solar_mass = M_sun kg)
    FromConstant { id: ConstantId },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[non_exhaustive]
pub enum LogBase {
    Ten,    // base 10 (all dB variants)
    E,      // base e (Neper)
    Two,    // base 2 (audio / bit-ratio contexts, reserved)
}
```

**Exact numbers.** Two types carry every scale. They have the same meaning
and differ in where they can live:

```rust
/// Catalog form, constant: (num / den) · 10^exp10 · π^pi
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StaticScale { pub num: i128, pub den: i128, pub exp10: i32, pub pi: i32 }

/// Computation form, arbitrary precision: ratio · π^pi
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Scale { ratio: BigRational, pi: i32 }

impl Scale {
    pub fn new(ratio: BigRational, pi: i32) -> Self;   // pi is set to 0 when ratio is 0
    pub fn ratio(&self) -> &BigRational;
    pub fn pi(&self) -> i32;
}
impl From<StaticScale> for Scale { /* exact */ }
```

`BigRational` is `num_rational::BigRational`, the type thales uses, taken
without default features so that `no_std + alloc` holds. The power of π is
needed because a degree is π/180 rad and a parsec is 648000/π au: neither is
rational, and rounding them would stop 180° from being exactly π.
A `StaticScale` has `den > 0`, `gcd(num, den) = 1` and neither divisible by
10; a CI test checks every entry. Every scale in § 5 is stored exactly.
Arithmetic on `Scale` lives in mathcore-unitalg.

The v0.1.0 catalog is covered by Linear / Affine / Logarithmic /
FromConstant. An `Expression`-based escape hatch was considered and
dropped — no current catalog entry requires it, and keeping the set
closed simplifies unitalg's case analysis. If a future catalog entry
genuinely needs symbolic conversion, the Conversion enum gains a
variant in a minor version bump.

### 2.7 `PrefixPolicy` — prefix admissibility

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum PrefixPolicy {
    None,                // no prefix (hour, day, foot, dB, …)
    SiDecimal,           // every SI prefix (km, MPa, mA, nF, …)
    SiMultiples,         // kilo and above only (Mpc, Gyr, kt, …)
    SiDecimalRestricted, // powers of 1000 only; no catalog entry uses it
}
```

`SiMultiples` serves units that are only ever scaled up: astronomical
distances and years, and the tonne. `SiDecimalRestricted` is not assigned
to any unit; it is the value a style-strict consumer applies in place of
`SiDecimal`. § 6.4 gives the policy of every unit.

The catalog's `applies_prefix` value combined with the catalog's
`canonical_symbol` and the prefix table determines the set of valid
input tokens for the unit.

### 2.8 `UnitExpression` — parallel mini-AST

```rust
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(tag = "kind", content = "value"))]
pub enum UnitExpression {
    /// Leaf: a named unit atom.
    Atom {
        id: UnitId,
        // left out of the output when None; missing and null both read as None
        prefix: Option<SiPrefix>,
    },
    /// Leaf: numeric literal (scale factor in unit arithmetic).
    Literal(Scale),
    /// Binary operator: Mul, Div, Pow.
    Binary {
        op: BinaryOp,
        left: Box<UnitExpression>,
        right: Box<UnitExpression>,
    },
    /// Unary operator: Neg (for additive-unification) or Inv (for division shortcut).
    Unary { op: UnaryOp, child: Box<UnitExpression> },
    /// Logarithmic operator family: Log10, Log2, Ln, Exp.
    Log {
        op: LogOp,
        argument: Box<UnitExpression>,
        // Reference base (for dB-family units carrying a reference)
        reference: Option<UnitId>,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum BinaryOp { Mul, Div, Pow, Add, Sub }

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum UnaryOp { Neg, Inv }

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum LogOp { Log10, Log2, Ln, Exp }
```

**Semantics of `Add`/`Sub` in `UnitExpression`:** these represent
*dimension-unification* operations, not pointwise addition of unit
values. `u + u` evaluates (via unitalg) to `u`, not `2u`. This is
encoded at the type level by the separate `UnitExpression` (as opposed
to reusing `Expression` which would imply pointwise arithmetic).

`Log` subtree is specialized for logarithmic units: the `reference`
field carries the reference-unit when the unit is a dB-family member
(e.g., dBm referenced to milliwatt). For plain log/ln/exp used in unit
algebra (thermodynamic entropy `k_B ln Ω`, etc.), `reference` is None.

**Wire format:**
```json
{"kind": "Atom", "value": {"id": "Meter", "prefix": "Kilo"}}
{"kind": "Binary", "value": {
    "op": "Div",
    "left": {"kind": "Atom", "value": {"id": "Meter"}},
    "right": {"kind": "Atom", "value": {"id": "Second"}}
}}
```

### 2.9 `SiPrefix` — prefix enum

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[non_exhaustive]
pub enum SiPrefix {
    Quecto, Ronto, Yocto, Zepto, Atto, Femto, Pico, Nano, Micro, Milli,
    Centi, Deci,
    Deca, Hecto,
    Kilo, Mega, Giga, Tera, Peta, Exa, Zetta, Yotta, Ronna, Quetta,
}

impl SiPrefix {
    pub const fn exponent(self) -> i32 { /* -30, -27, -24, ..., 30 */ }
    pub const fn symbol(self) -> &'static str { /* "q", "r", ..., "Q" */ }
    pub const fn is_power_of_3(self) -> bool { /* true except Centi/Deci/Deca/Hecto */ }
}
```

**Prefix symbols (strict, case-sensitive):**

| Prefix | Symbol | Exponent |
|---|---|---|
| Quecto | `q` | 10⁻³⁰ |
| Ronto | `r` | 10⁻²⁷ |
| Yocto | `y` | 10⁻²⁴ |
| Zepto | `z` | 10⁻²¹ |
| Atto | `a` | 10⁻¹⁸ |
| Femto | `f` | 10⁻¹⁵ |
| Pico | `p` | 10⁻¹² |
| Nano | `n` | 10⁻⁹ |
| Micro | `μ` (U+03BC) or `µ` (U+00B5) | 10⁻⁶ |
| Milli | `m` | 10⁻³ |
| Centi | `c` | 10⁻² |
| Deci | `d` | 10⁻¹ |
| Deca | `da` | 10¹ |
| Hecto | `h` | 10² |
| Kilo | `k` | 10³ |
| Mega | `M` | 10⁶ |
| Giga | `G` | 10⁹ |
| Tera | `T` | 10¹² |
| Peta | `P` | 10¹⁵ |
| Exa | `E` | 10¹⁸ |
| Zetta | `Z` | 10²¹ |
| Yotta | `Y` | 10²⁴ |
| Ronna | `R` | 10²⁷ |
| Quetta | `Q` | 10³⁰ |

**Important: ASCII `u` is NOT accepted as Micro.** The AtomicMassUnit
(`u`) claims this letter as its canonical alias. Micro must be written
as `μ` (Greek letter) or `µ` (Unicode MICRO SIGN, U+00B5) — both
canonical. Fall-back plain-text input: spell out `micro` or use the
composite unit name directly (`micrometer` matches via alias lookup).

Binary prefixes (Kibi/Mebi/…) are NOT included. Removed with infotech
per session 14.

---

## 3. The `Conversion::FromConstant` mechanism

When a unit's scale factor is the value of a physical constant (solar
mass expressed in kilograms, electronvolt expressed in joules for a
conversion into SI), the `Conversion` is `FromConstant { id: ConstantId }`.

At conversion time, unitalg queries mathcore-constants for the
constant's value. mathcore-units never stores numerical values of
constants — it stores only `ConstantId`.

Example: the unit `SolarMass` has `conversion: Conversion::FromConstant {
id: ConstantId::SolarMass }`. A user writing `1.5 M_sun` parses as
quantity with unit SolarMass; when thales or unitalg converts this to
kilograms, it looks up ConstantId::SolarMass in mathcore-constants,
gets its kg value, multiplies.

---

## 4. `ConstantId` enum (ID-only)

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[non_exhaustive]
pub enum ConstantId {
    // --- Fundamental physical (CODATA exact) ---
    SpeedOfLight,            // c = 299_792_458 m/s exactly
    PlanckConstant,          // h = 6.62607015e-34 J·s exactly
    ReducedPlanckConstant,   // ℏ = h / (2π)
    ElementaryCharge,        // e = 1.602176634e-19 C exactly
    BoltzmannConstant,       // k_B = 1.380649e-23 J/K exactly
    AvogadroNumber,          // N_A = 6.02214076e23 mol⁻¹ exactly
    // --- Fundamental physical (measured with uncertainty) ---
    GravitationalConstant,   // G
    FineStructureConstant,   // α
    ElectronMass, ProtonMass, NeutronMass,
    ElectronChargeToMass,    // e/m_e
    VacuumPermittivity,      // ε₀
    VacuumPermeability,      // μ₀ (exact by definition, but depends on system)
    // --- Astronomical ---
    SolarMass, EarthMass, JupiterMass, LunarMass,
    SolarRadius, EarthRadius,
    SolarLuminosity,
    AstronomicalUnit, LightYear, Parsec,    // defined-exact distances
    // --- Mathematical ---
    Pi, E, EulerMascheroni, GoldenRatio,
    // --- Chemical (examples; catalog expands) ---
    MolarGasConstant, FaradayConstant, RydbergConstant, StefanBoltzmannConstant,
    // --- Nuclear / atomic ---
    AtomicMassUnit,          // u = 1/12 mass of C-12
    BohrRadius, BohrMagneton, NuclearMagneton,
    ComptonWavelength,
}
```

`ConstantId` lives in mathcore-units so mathcore-units's catalog can
reference constants in `Conversion::FromConstant`. The actual values
(with units, uncertainties, citations) live in mathcore-constants.

**ConstantSpec unit-field contract:** mathcore-constants's
`ConstantSpec` will carry its unit as a `UnitExpression` (from § 2.8),
NOT a single `UnitId`. This is required because many constants have
compound units (`G` is m³·kg⁻¹·s⁻², `k_B` is J·K⁻¹, `N_A` is mol⁻¹,
`σ` is W·m⁻²·K⁻⁴). A single `UnitId` cannot express these. The
mathcore-constants spec embeds the UnitExpression type from here
without introducing a parallel type.

**Astronomy units in both enums:** `AstronomicalUnit`, `LightYear`,
`Parsec` appear in both the `UnitId` enum (as scaled-meter length
units) and the `ConstantId` enum (as named physical quantities). This
is intentional, not redundant:
- As `UnitId`: user writes `5 ly` meaning five lightyears of length
- As `ConstantId`: user writes `c · t / lightyear` where `lightyear`
  is a named physical distance constant in a main expression
The two use cases are disjoint (unit context vs. main-expression
context), and both are legitimate. The UnitId-side conversion is
`Linear { scale }` with the exact IAU value baked in; the
ConstantId-side carries the same value with citation metadata.
This split keeps mathcore-units pure-data (no physical numbers) and
mathcore-constants free to evolve its value schema independently.

---

## 5. Catalog

The catalog is a static `&'static [UnitSpec]` with a lookup index
`fn lookup_unit_id(UnitId) -> &'static UnitSpec`. Details of each
category below.

### 5.1 SI base (7 + radian)

| UnitId | Symbol | Dimension | Conversion |
|---|---|---|---|
| Meter | m | Length | Linear { scale: 1 } |
| Kilogram | kg | Mass | Linear { scale: 1 } |
| Second | s | Time | Linear { scale: 1 } |
| Ampere | A | Current | Linear { scale: 1 } |
| Kelvin | K | Temperature | Linear { scale: 1 } |
| Mole | mol | Amount | Linear { scale: 1 } |
| Candela | cd | Luminosity | Linear { scale: 1 } |
| Radian | rad | Angle | Linear { scale: 1 } |

All SI base have `system: SI`.

Steradian (sr) is a catalog entry with `dimension: empty` and
`display_name: "steradian"`. Not a base dimension.

### 5.2 SI derived named

| UnitId | Symbol | Dimension | Composition | Notes |
|---|---|---|---|---|
| Hertz | Hz | T⁻¹ | s⁻¹ | |
| Newton | N | L·M·T⁻² | kg·m·s⁻² | |
| Pascal | Pa | L⁻¹·M·T⁻² | N·m⁻² | |
| Joule | J | L²·M·T⁻² | N·m | |
| Watt | W | L²·M·T⁻³ | J·s⁻¹ | |
| Coulomb | C | T·I | A·s | |
| Volt | V | L²·M·T⁻³·I⁻¹ | W·A⁻¹ | |
| Farad | F | L⁻²·M⁻¹·T⁴·I² | C·V⁻¹ | |
| Ohm | Ω | L²·M·T⁻³·I⁻² | V·A⁻¹ | Alias: "ohm" (ASCII) |
| Siemens | S | L⁻²·M⁻¹·T³·I² | A·V⁻¹ | |
| Weber | Wb | L²·M·T⁻²·I⁻¹ | V·s | |
| Tesla | T | M·T⁻²·I⁻¹ | Wb·m⁻² | **Case-sensitive bare `T` = Tesla, always** |
| Henry | H | L²·M·T⁻²·I⁻² | Wb·A⁻¹ | |
| Lumen | lm | J | cd·sr | (steradian is dimensionless) |
| Lux | lx | L⁻²·J | lm·m⁻² | |
| Becquerel | Bq | T⁻¹ | s⁻¹ | |
| Gray | Gy | L²·T⁻² | J·kg⁻¹ | |
| Sievert | Sv | L²·T⁻² | J·kg⁻¹ | Same dimension as Gy; different meaning |
| Katal | kat | T⁻¹·N | mol·s⁻¹ | |
| DegreeCelsius | °C | Temperature | — | Affine { scale: 1, offset: 273.15 } |

Each is `Linear { scale: 1 }` unless noted, and k = 1 for every composition.

### 5.3 SI-derived additional

| UnitId | Symbol | Dimension | Notes |
|---|---|---|---|
| Liter | L, l | L³ | Linear { scale: 10⁻³ }; composed: m³. Uppercase `L` canonical. |
| Minute | min | Time | Linear { scale: 60 } |
| Hour | h | Time | Linear { scale: 3600 } |
| Day | d | Time | Linear { scale: 86400 } |
| Year | yr | Time | Linear { scale: 31557600 } (Julian year exact) |
| Degree | ° | Angle | Linear { scale: π/180 }; alias "deg" |
| ArcMinute | ′ | Angle | Linear { scale: π/10800 }; alias "arcmin" |
| ArcSecond | ″ | Angle | Linear { scale: π/648000 }; alias "arcsec" |
| Electronvolt | eV | Energy | Linear { scale: 1.602176634e-19 } (exact); composed: C·V, k = 1.602176634 × 10⁻¹⁹ |
| AstronomicalUnit | au | Length | Linear { scale: 149597870700 } (IAU 2012 exact) |
| LightYear | ly | Length | Linear { scale: 9460730472580800 } (c · Julian year, exact) |
| Parsec | pc | Length | Linear { scale: 648000 · 149597870700 · π⁻¹ } (exact, IAU 2015) |
| Bar | bar | Pressure | Linear { scale: 100000 } |
| Torr | Torr | Pressure | Linear { scale: 101325/760 } |
| Atmosphere | atm | Pressure | Linear { scale: 101325 } (exact) |
| Mmhg | mmHg | Pressure | Linear { scale: 133.322387415 } |
| Barn | b | Area | Linear { scale: 10⁻²⁸ }; composed: m² |
| Jansky | Jy | M·T⁻² | Linear { scale: 10⁻²⁶ }; composed: W·m⁻²·Hz⁻¹ |
| Hectare | ha | Area | Linear { scale: 10000 }; composed: m² |
| Tonne | t | Mass | Linear { scale: 1000 } |
| WattHour | Wh | Energy | Linear { scale: 3600 }; composed: W·h. `kWh` is kilo + Wh. |
| AmpereHour | Ah | T·I | Linear { scale: 3600 }; composed: A·h. `mAh` is milli + Ah. |
| VoltAmpere | VA | Power | Linear { scale: 1 }; composed: V·A. Apparent power. |
| Calorie | cal | Energy | Linear { scale: 4.184 } (thermochemical, exact) |
| KilogramForce | kgf | L·M·T⁻² | Linear { scale: 9.80665 } (exact); composed: kg·m·s⁻² |
| Knot | kn | L·T⁻¹ | Linear { scale: 1852/3600 } (exact); composed: nmi·h⁻¹ |

VoltAmpere has the dimension and scale of the watt, and AmpereHour the
dimension of the coulomb. As with Gray and Sievert, they are separate units
because they name different quantities.

### 5.4 SI-derived legacy (CGS heritage, still in active use)

CGS as a system is dropped (§ 2.3). A handful of CGS-heritage units
remain in active scientific use and are retained as ordinary
SI-derived entries with explicit scale factors — same category as bar,
torr, and mmHg. Obsolete CGS EM variants (StatVolt, StatAmpere,
StatCoulomb, Oersted, Maxwell, abampere / abvolt) are dropped.

| UnitId | Symbol | System | Notes |
|---|---|---|---|
| Gram | g | SI | Linear { scale: 10⁻³ } → kg. Prefix target for sub-kg masses (mg, μg, ng). Required because SI base kg already carries `kilo`. |
| Dyne | dyn | SI | Force; Linear { scale: 10⁻⁵ } → newton; composed: g·m·s⁻². Astrophysics / older literature. |
| Erg | erg | SI | Energy; Linear { scale: 10⁻⁷ } → joule; composed: dyn·m. Astrophysics luminosities (1 L_sun ≈ 3.828 × 10³³ erg/s). |
| Poise | P | SI | Dynamic viscosity; Linear { scale: 0.1 } → Pa·s; composed: Pa·s. Rheology / petroleum literature. |
| Stokes | St | SI | Kinematic viscosity; Linear { scale: 10⁻⁴ } → m²/s; composed: m²·s⁻¹. Similar context. |
| Gauss | G | SI | Magnetic flux density; Linear { scale: 10⁻⁴ } → tesla. Astrophysics pulsar / stellar-field literature. **Case-sensitive: bare `G` = Gauss, not Giga prefix.** |

**Collision alert:** bare `G` = Gauss. The prefix `G` (giga) composes
only when followed by a unit symbol: `Gm` = gigameter, `GHz` = gigahertz.
Bare standalone `G` in a unit expression is Gauss. The gravitational
constant `G` is not a unit — it lives in the constants namespace and
in a unit-expression context never collides (constants don't appear in
unit-expression leaves). If a user's main expression uses `G` as the
gravitational constant, the token resolves in the main-expression
space, not the unit-annotation space.

### 5.5 Imperial (UK default; US variants explicit)

"Imperial" refers to the UK system post-1824. Length and mass units
are UK = US (post-1959 international agreement). Volume units
differ — UK variant is the default UnitId, US variant is explicit.

| UnitId | Symbol | Dimension | Linear scale → SI canonical |
|---|---|---|---|
| Foot | ft | Length | 0.3048 (exact, UK = US) |
| Inch | in | Length | 0.0254 (exact, UK = US) |
| Yard | yd | Length | 0.9144 (exact, UK = US) |
| Mile | mi | Length | 1609.344 (exact, UK = US statute mile) |
| NauticalMile | nmi | Length | 1852 (exact) |
| Pound | lb | Mass | 0.45359237 (exact, UK = US) |
| Ounce | oz | Mass | 0.028349523125 (UK = US avoirdupois) |
| Slug | slug | Mass | 0.45359237 · 9.80665 / 0.3048 (exact, ≈ 14.5939); composed: lbf·s²·ft⁻¹ |
| Grain | gr | Mass | 6.479891e-5 |
| Gallon | gal | Volume | 4.54609e-3 (exact, **UK gallon**) |
| Quart | qt | Volume | 1.1365225e-3 (UK, = ¼ UK gallon) |
| Pint | pt | Volume | 5.6826125e-4 (UK, = ⅛ UK gallon) |
| FluidOunce | floz | Volume | 2.84130625e-5 (UK, = 1/160 UK gallon) |
| GallonUS | gal_us | Volume | 3.785411784e-3 (exact, US) |
| QuartUS | qt_us | Volume | 9.46352946e-4 (US) |
| PintUS | pt_us | Volume | 4.73176473e-4 (US) |
| FluidOunceUS | floz_us | Volume | 2.95735295625e-5 (US) |
| DegreeFahrenheit | °F | Temperature | Affine { scale: 5/9, offset: (273.15 - 32·5/9) } |
| DegreeRankine | °R | Temperature | Linear { scale: 5/9 } |
| FootPound | ft_lbf | Energy | 0.3048 · 0.45359237 · 9.80665 (exact, ≈ 1.35582); composed: ft·lbf |
| BritishThermalUnit | BTU | Energy | 1055.05585262 (exact, IT definition; catalog note lists variants) |
| Horsepower | hp | Power | 550 · 0.3048 · 0.45359237 · 9.80665 (exact, ≈ 745.700; mechanical HP; metric HP differs, not in catalog); composed: ft_lbf·s⁻¹ |
| PoundForce | lbf | L·M·T⁻² | 0.45359237 · 9.80665 (exact, ≈ 4.44822); composed: lb·m·s⁻² |
| PoundPerSquareInch | psi | Pressure | 0.45359237 · 9.80665 / 0.0254² (exact, ≈ 6894.76); composed: lbf·in⁻² |
| MilePerHour | mph | L·T⁻¹ | 0.44704 (exact); composed: mi·h⁻¹ |

**One token per symbol.** A catalog symbol never contains an operator or a
space, because the expression parser splits on them. `ft·lbf` is therefore
parsed as foot times pound-force, which has the value of FootPound; the
single token is `ft_lbf`. The older `ft·lb` is not accepted for energy: it
reads as length times mass. The sound pressure level is `dBSPL`.

**Strict alias enforcement — mass units:**
- `gr` → **Grain** only. Never accepted as Gram abbreviation.
- `g` → **Gram** only (§ 5.4 legacy entry).
- Users wanting Gram must use `g`; `gr` is imperial grain.
- Catalog's alias table enforces this via audit.

**Alias convention for US volume variants:** the US-specific UnitIds
accept aliases like `usgal`, `gal_us`, `us_gallon`, `gallon_us`. The
bare `gal` alias resolves to UK Gallon (the default). Callers targeting
US context must explicitly say `gal_us`.

### 5.5a Mass (commercial / specialty)

| UnitId | Symbol | Dimension | Conversion |
|---|---|---|---|
| Carat | ct | Mass | Linear { scale: 2e-4 } (exact, 200 mg per ISO metric carat) |

Alias `ct` — no collision: Tonne admits multiples only (§ 6.4), so `ct` has
no reading as centi-tonne.

Karat (as in gold purity, e.g., 18-karat gold) is a ratio, not a mass
unit — NOT in catalog. Use `PartsPerX` or a fraction for purity.

### 5.5b Radiation (specialty)

| UnitId | Symbol | Dimension | Conversion |
|---|---|---|---|
| Curie | Ci | T⁻¹ | Linear { scale: 3.7e10 } → Bq (exact) |
| Roentgen | R | M⁻¹·T·I | Linear { scale: 2.58e-4 } → C/kg (exact); composed: C·kg⁻¹ |

### 5.6 Logarithmic units

| UnitId | Symbol | Conversion |
|---|---|---|
| Decibel | dB | Logarithmic { reference: None, reference_scale: 1, base: Ten, factor: 10 } — plain power ratio |
| DecibelMilliwatt | dBm | Logarithmic { reference: Some(Watt), reference_scale: 10⁻³, base: Ten, factor: 10 } |
| DecibelWatt | dBW | Logarithmic { reference: Some(Watt), reference_scale: 1, base: Ten, factor: 10 } |
| DecibelSpl | dBSPL | Logarithmic { reference: Some(Pascal), reference_scale: 2×10⁻⁵, base: Ten, factor: 20 } |
| Neper | Np | Logarithmic { reference: None, reference_scale: 1, base: E, factor: 1 } |

The `reference_scale` encodes the per-variant reference level directly,
eliminating the earlier "offset for milli/μPa" prose workaround. For dB
variants with no physical reference (plain dB, Np), `reference` is
`None` and `reference_scale` is 1.

**Note on dB amplitude vs. power:** power dB uses factor 10 (`10 log10(P/P_ref)`);
amplitude dB uses factor 20 (`20 log10(A/A_ref) = 10 log10(A²/A_ref²)`).
The spec stores `factor` per dB variant.

### 5.7 Constants-used-as-units

| UnitId | Symbol | Dimension | Conversion |
|---|---|---|---|
| SolarMass | M_sun (also ☉) | Mass | FromConstant { id: SolarMass } |
| EarthMass | M_⊕ (also M_earth) | Mass | FromConstant { id: EarthMass } |
| JupiterMass | M_J | Mass | FromConstant { id: JupiterMass } |
| LunarMass | M_☾ (also M_moon) | Mass | FromConstant { id: LunarMass } |
| ElectronMass | m_e | Mass | FromConstant { id: ElectronMass } |
| ProtonMass | m_p | Mass | FromConstant { id: ProtonMass } |
| NeutronMass | m_n | Mass | FromConstant { id: NeutronMass } |
| SolarRadius | R_sun | Length | FromConstant { id: SolarRadius } |
| EarthRadius | R_⊕ | Length | FromConstant { id: EarthRadius } |
| SolarLuminosity | L_sun | Power | FromConstant { id: SolarLuminosity } |
| AtomicMassUnit | u (or Da / dalton) | Mass | FromConstant { id: AtomicMassUnit } |

Astronomical/particle-mass symbols use subscripts (`_sun`, `_earth`,
`_e`, `_p`, `_n`) to avoid collision with standalone unit letters or
prefixes. Unicode glyphs (`⊙`, `⊕`, `☾`) accepted as aliases where
unambiguous.

### 5.8 Dimensionless

| UnitId | Symbol | Dimension | Notes |
|---|---|---|---|
| Count | — | empty | Pure counting |
| Percent | % | empty | Linear { scale: 0.01 } |
| PerMille | ‰ | empty | Linear { scale: 0.001 } |
| PartsPerMillion | ppm | empty | Linear { scale: 1e-6 } |
| PartsPerBillion | ppb | empty | Linear { scale: 1e-9 } |
| Steradian | sr | empty | (named dimensionless) |

---

## 6. Aliases and the collision audit

### 6.1 Alias lookup

Alias table:

```rust
pub fn lookup_alias(s: &str) -> Option<UnitId>;
pub fn lookup_with_prefix(s: &str) -> Option<(Option<SiPrefix>, UnitId)>;

/// Tokens that name a prefix and a unit together and cannot be split.
pub static PREFIXED_ALIASES: &[(&str, SiPrefix, UnitId)];
```

**Resolution order** (`lookup_with_prefix`):
1. Exact match of the whole token against canonical symbols and aliases.
2. Exact match against `PREFIXED_ALIASES`: `mas` and `μas` (also `µas`), the
   astronomers' milli- and micro-arcsecond. They need their own table
   because `as` alone is the attosecond.
3. Prefix decomposition: for each prefix symbol the token starts with, the
   rest must be a canonical symbol or alias of a unit whose policy (§ 6.4)
   admits that prefix. Two prefixes are never combined.
4. Otherwise the token is not a valid unit.

`lookup_alias` performs step 1 only.

**Example resolutions:**
- `"m"` → `(None, Meter)` via direct match
- `"km"` → no direct match; try `k` prefix + `m` → `(Some(Kilo), Meter)`
- `"cm"` → prefix decomposition `c` (Centi) + `m` (Meter) →
  `(Some(Centi), Meter)`. Centimeter is NOT a standalone UnitId (dropped
  with CGS system simplification); the prefix machinery handles it.
- `"T"` → direct match to Tesla. Never decomposed to Tera + nothing.
- `"TT"` → no direct match; prefix decomp: `T` + `T` → `(Some(Tera), Tesla)`.
- `"ms"` → no direct match; prefix decomposition → `(Some(Milli), Second)`.
  A meter-second needs an explicit operator (`m·s`).
- `"kkg"` → rejected: Kilogram admits no prefix, since it already has one.

### 6.2 Alias list (by UnitId; non-exhaustive, catalog freeze will be exhaustive)

| UnitId | Aliases |
|---|---|
| Meter | metre, meters, metres |
| Kilogram | kilogramme, kilos |
| Second | sec, seconds, secs |
| Ampere | amp, amps |
| Celsius (Degree) | degC, celcius |
| Fahrenheit | degF |
| Ohm | ohm, Ω (Unicode) |
| Micro (prefix) | µ (U+00B5), μ (U+03BC) — NOT `u`; `u` is AtomicMassUnit |
| LightYear | ly, lyr, light-year, lightyear, lt-yr |
| Parsec | pc |
| AstronomicalUnit | AU, au |
| Year | yr, year, years (no single-letter alias — `y` is Yocto prefix) |
| Minute | min, minutes |
| Hour | h, hr, hour, hours (`h` is the canonical symbol; Hecto needs a companion atom) |
| Day | d, day, days (`d` is the canonical symbol; Deci needs a companion atom) |
| SolarMass | M_sun, M_⊙, M_☉, Msun |
| ElectronMass | m_e, me |
| ArcSecond | ″, arcsec; prefixed: mas, μas, µas |
| FootPound | ft_lbf, ftlbf |
| DecibelSpl | dBSPL, dB_SPL |
| Percent | % |
| PerMille | ‰, permille |
| AtomicMassUnit | u, Da, dalton — `u` is the canonical AMU alias; Micro prefix must use `μ`/`µ` |

### 6.3 Collision audit rules

**Zero-tolerance policy:** before catalog freeze, a comprehensive
audit confirms no ambiguity exists. The audit tests (run in CI):

1. **Uniqueness:** for every alias string `s` in the alias table,
   `lookup_alias(s)` returns exactly one `UnitId`.
2. **Prefix vs. atom:** for every 1-character and 2-character alias
   `s`, if `s` also equals an `SiPrefix::symbol()`, the atom-
   interpretation takes precedence (i.e., the atom is also a direct
   catalog entry).
3. **Prefix + atom uniqueness:** for every token `t` of length ≥ 2, at
   most one decomposition `(prefix, atom)` is valid; if multiple,
   catalog must either (a) list one of them as a direct canonical
   alias (resolving by precedence rule) or (b) reject the token (no
   such unit accepted; consumer must use unambiguous form).
4. **Case-sensitivity:** `m` and `M`, `g` and `G`, `t` and `T` resolve
   to different units or prefixes. Catalog audit enforces case-sensitive
   uniqueness.
5. **Constant namespace separation:** a bare ASCII letter that matches
   both a unit symbol and a constant symbol is always resolved to the
   unit in *unit-annotation context*. The constant interpretation is
   valid only in *main-expression context*, where unitalg's tokenizer
   is not invoked. (Example: `G` is Gauss when in a unit expression,
   `G` is the gravitational constant when in a main expression
   variable — or `G_N` / `G` with constants-namespace flag.)

**Known collision resolutions (decided in spec, to be validated by audit):**

| Token | Resolves to | Rationale |
|---|---|---|
| `T` | Tesla | Case-sensitive; bare standalone = atom |
| `TT` | (Tera, Tesla) | Prefix decomp; no direct alias |
| `G` | Gauss (in unit context) | Bare atom takes precedence over Giga prefix |
| `Gm` | (Giga, Meter) | No direct alias `Gm`; decomp succeeds |
| `ms` | (Milli, Second) | Prefix decomp; juxtaposition is never read as a product |
| `mas` | (Milli, ArcSecond) | `PREFIXED_ALIASES` |
| `as` | (Atto, Second) | Prefix decomp; not an arcsecond |
| `au` | AstronomicalUnit | Direct alias, over atto + `u` |
| `kg` | Kilogram | Direct symbol, over kilo + `g`; same quantity |
| `m` | Meter | Bare, case-sensitive; Milli prefix needs a companion atom |
| `h` | Hour | Bare atom; Hecto prefix needs companion atom |
| `hm` | (Hecto, Meter) | Prefix decomp |
| `d` | Day | Bare atom; Deci prefix needs companion atom |
| `cm` | (Centi, Meter) | Prefix decomp; Centimeter is NOT its own UnitId (dropped with CGS system simplification) |
| `c` | (Centi, ???) invalid alone; reserved as constant in main-expr context | Prefixes never standalone. `c` = speed-of-light in main expression; `c` bare in unit annotation is an error. |
| `e` | Reserved as electron-charge constant (main-expr); not a unit symbol | The letter is not a unit. Eulerian `e` lives in constants namespace, referenced as needed. |
| `rad` | Radian (unit) | Radiation absorbed-dose `rad` dropped from catalog to prevent collision; Gray (Gy) replaces it |
| `rem` | (undefined, reject) | Rem dropped from catalog (obsolete, Sievert replaces); token rejected in unit context |
| `u` | AtomicMassUnit | Direct alias for AMU. Micro prefix requires `μ` (U+03BC) or `µ` (U+00B5); ASCII `u` never resolves to Micro |
| `P` | Poise | Bare atom; Peta prefix needs companion |
| `R` | Roentgen | Bare atom; Ronna prefix needs companion (10²⁷ scale absurd in practice) |
| `ct` | Carat | Direct symbol; Tonne admits no centi |
| `gr` | Grain (imperial) | Direct alias; NEVER resolves to Gram |
| `g` | Gram | Bare atom; prefix target for sub-kg masses |

### 6.4 Prefix admissibility per unit

Every catalog entry states its policy:

| Policy | Units |
|---|---|
| `SiDecimal` | Meter, Second, Ampere, Kelvin, Mole, Candela, Radian, Steradian; all of § 5.2 except DegreeCelsius; Liter, Electronvolt, Bar, Torr, Barn, Jansky, WattHour, AmpereHour, VoltAmpere, Calorie; all of § 5.4; Curie, Roentgen; AtomicMassUnit |
| `SiMultiples` | Year, LightYear, Parsec, Tonne |
| `None` | Kilogram, DegreeCelsius, Minute, Hour, Day, Degree, ArcMinute, ArcSecond, AstronomicalUnit, Atmosphere, Mmhg, Hectare, KilogramForce, Knot; all of § 5.5, § 5.5a and § 5.6; all of § 5.7 except AtomicMassUnit; all of § 5.8 except Steradian |

Rationale: a prefix is admitted where it is written in practice (`Mpc`,
`Gyr`, `kDa`, `kcal`), and refused where it is not, because each refusal
removes possible collisions: `min` can only be a minute, since Inch takes no
prefix, and `ft` only a foot, since Tonne takes no femto. The second is an
SI unit and takes every prefix (`ms`, `ks`). Kilogram takes none because the
prefix target for mass is Gram.

---

## 7. Wire format summary

Wire format is stable for v0.x. Two rules cover it:

- An enum without data is a plain string, the variant name: `"Meter"`,
  `"Kilo"`, `"Div"`, `"SI"`. This is serde's default. It covers BaseDim,
  System, UnitId, ConstantId, SiPrefix, LogBase, BinaryOp, UnaryOp and LogOp.
- `UnitExpression`, the one enum that carries data, uses
  `#[serde(tag = "kind", content = "value")]`.

`Dimension` is an object of non-zero exponents (§ 2.2). `Scale` is an object
with the ratio as a string in lowest terms and the power of π, which is left
out when zero: `{"ratio": "1/180", "pi": 1}`, `{"ratio": "1000"}`. A string
keeps arbitrary precision, which JSON numbers do not. Reading a ratio that is
not in lowest terms normalizes it; a zero denominator is an error. A missing or
null `prefix` is no prefix. Catalog types are not serialized.

Example document (Expression + unit annotation, wire format):
```json
{
  "expression": { ... mathlex Expression JSON ... },
  "annotations": {
    "x": {
      "unit": {
        "kind": "Binary",
        "value": {
          "op": "Div",
          "left": {"kind": "Atom", "value": {"id": "Meter"}},
          "right": {"kind": "Atom", "value": {"id": "Second"}}
        }
      }
    }
  }
}
```

---

## 8. Crate layout

```
mathcore-units/
├── Cargo.toml
├── LICENSE
├── README.md
├── CLAUDE.md
├── SPECIFICATION.md                  # this file
├── src/
│   ├── lib.rs                        # public re-exports + crate docs
│   ├── dimension.rs                  # BaseDim, Dimension
│   ├── system.rs                     # System
│   ├── unit_id.rs                    # UnitId (full enum)
│   ├── prefix.rs                     # SiPrefix + PrefixPolicy
│   ├── scale.rs                      # StaticScale, Scale
│   ├── conversion.rs                 # Conversion, LogBase
│   ├── constant_id.rs                # ConstantId
│   ├── unit_expression.rs            # UnitExpression, BinaryOp, UnaryOp, LogOp
│   ├── catalog/
│   │   ├── mod.rs                    # master lookup functions
│   │   ├── si_base.rs                # 7 SI base + radian
│   │   ├── si_derived.rs             # Hz, N, J, W, V, …, °C, liter, minute, hour, …
│   │   ├── si_legacy.rs              # Gram, Dyne, Erg, Gauss, Poise, Stokes (CGS heritage)
│   │   ├── imperial.rs               # UK default + US variants
│   │   ├── specialty.rs              # Curie, Roentgen, Carat
│   │   ├── logarithmic.rs            # dB family + Neper
│   │   ├── constants_as_units.rs     # SolarMass, ElectronMass, …
│   │   └── dimensionless.rs          # Count, %, ‰, ppm, ppb, sr
│   └── alias.rs                      # alias + prefix decomposition
└── tests/
    ├── alias_collision_audit.rs      # CI-gated: zero ambiguity
    ├── serde_roundtrip.rs
    ├── composition.rs                # § 2.5.1 rules
    └── catalog_coverage.rs           # all UnitId have a UnitSpec; exact scales
```

---

## 9. Versioning

- v0.1.0 ships with the types defined here + the full catalog.
- Minor versions: additions (new UnitId variants, new aliases, new
  ConstantId variants).
- Breaking change: any variant rename, variant removal, wire-format
  change. Requires major bump coordinated with thales.
- Feature flags:
  - `default = ["std"]`
  - `std`: enables `std` in num-rational and serde. The crate itself needs
    only `alloc`.
  - `serde`: enables serde derives.

---

## 10. Requirements summary (MU-1..MU-N)

| ID | Requirement | Severity |
|---|---|---|
| MU-1 | 8-dimension BaseDim enum (7 SI + angle); solid_angle NOT a base dim | Blocker |
| MU-2 | Dimension as sparse BTreeMap<BaseDim, i32> with zero-omission | Blocker |
| MU-3 | 3-entry System enum (SI / Imperial / None); MKS, CGS, Natural, Planck not as Systems | Blocker |
| MU-4 | UnitId enum, `#[non_exhaustive]`, serialized as its variant name | Blocker |
| MU-5 | Catalog: SI base + SI derived named + SI-derived additional + SI-derived legacy (CGS heritage) + Imperial (UK default + US variants) + logarithmic + constants-as-units + dimensionless | Blocker |
| MU-6 | Conversion enum with 4 variants: Linear / Affine / Logarithmic / FromConstant; every scale exact, including powers of π | Blocker |
| MU-7 | ConstantId enum (ID-only, values in mathcore-constants) | Blocker |
| MU-8 | UnitExpression parallel mini-AST with restricted operators (no trig, no calculus, no relation); `+` and `−` carry dimension-unification semantics, not pointwise arithmetic | Blocker |
| MU-9 | Exhaustive alias + prefix-decomposition audit with zero ambiguity, CI-enforced | Blocker |
| MU-10 | Case-sensitive tokenization; single-letter bare symbols always atoms (T = Tesla, G = Gauss); prefixes compose only with a companion atom | Blocker |
| MU-11 | serde wire format stable for v0.x; golden fixtures per variant | Required |
| MU-12 | `no_std + alloc` support behind feature flag | Required |
| MU-13 | Crate publishes with no logic — only data + types + lookup tables | Required |
| MU-14 | Documentation coverage: README + WIRE-FORMAT + this SPECIFICATION | Required |
| MU-15 | Unicode glyph aliases always-on (µ, Ω, ⊙, ⊕, ☾, etc.); no feature flag | Required |
| MU-17 | Composed units record their composition; the four rules of § 2.5.1 hold | Blocker |
| MU-18 | The catalog is a `static` table of constant data, identical with and without `std` | Blocker |
| MU-19 | Every catalog entry states a prefix policy; `kpc`, `Mpc`, `Gyr`, `kWh`, `mas` resolve, `kkg` does not | Required |
| MU-16 | Imperial volume units: UK default, US explicit variants (`Gallon` = UK, `GallonUS` = US; same pattern for pint/quart/floz) | Required |

---

## 11. Resolved decisions

Decisions confirmed during spec review (2026-04-22):

1. **Solid angle dropped** as a base dimension. Steradian remains as
   a dimensionless named unit in the catalog.
2. **Infotech dropped entirely.** No bit / byte / flops / ips / MTBF
   in v0.1.0. No digital-SNR dB variants either — dB family keeps
   physical-reference variants (dBm, dBW, dB SPL, Neper) only.
3. **`SiDecimalRestricted` ships** as an opt-in PrefixPolicy value.
   Default remains `SiDecimal`. Style-strict consumers can select
   power-of-3-only prefix admission.
4. **Unicode aliases always-on.** No feature flag for alias availability.
5. **`Conversion::Expression` dropped.** Conversion enum closes at 4
   variants. Escape hatch reintroduced in a later minor version if a
   real use case surfaces.
6. **CGS dropped as a System.** Still-relevant units (Gram, Dyne,
   Erg, Poise, Stokes, Gauss) retained as SI-derived legacy entries.
   Obsolete EM variants (StatVolt / StatCoulomb / StatAmpere /
   Oersted / Maxwell / abampere-abvolt) removed from UnitId entirely.
7. **Imperial = UK default, US explicit.** Length and mass UK = US
   (post-1959 international agreement); volume UK default with US
   variants as separate UnitIds.
8. **MKS, Natural, Planck dropped as Systems.** MKS was pre-SI,
   absorbed. Natural's only practical-use unit (eV) is an SI-derived
   energy entry. Planck units are deferred to a future catalog
   addition, not v0.1.0 scope.
9. **Rad (radiation absorbed dose) dropped.** Alias `rad` collides with
   Radian. Gray (Gy, SI) covers the same quantity. Obsolete.
10. **Rem dropped.** Sievert (Sv, SI) replaces. Obsolete.
11. **Micro prefix requires `μ` or `µ`.** ASCII `u` is AtomicMassUnit
    (AMU) only. Plain-text Micro input uses `μ`/`µ` directly, or the
    user spells the composite unit (e.g., `micrometer`).
12. **`gr` = Grain (imperial) only.** Never accepted as Gram
    abbreviation. Gram is `g`.
13. **Carat added.** Metric carat (ISO), 200 mg exactly, alias `ct`.
    No collision — centi-tonne decomposition absurd in practice.

Decided on 2026-12-22, when Chris accepted the scope and asked for "the
composed units as well like eV":

14. **Composed units are first-class.** The catalog records what each one is
    a product of (§ 2.5.1). Added because they are in everyday use: Wh, Ah,
    VA, cal, kgf, kn, lbf, psi, mph.
15. **Scales are exact, with a power of π.** `Scale` and `StaticScale`
    replace the unnamed `Rational` (issue 1).
16. **The catalog is constant data** (issue 2), and `Dimension` keeps its map
    private.
17. **Extensible enums are `#[non_exhaustive]`** (issue 3).
18. **Enums without data serialize as strings** (issue 4).
19. **Every unit has a prefix policy**, with `SiMultiples` added and the
    unused `Binary` removed (issue 5). This replaces the earlier rule that
    parsec, light-year and year take no prefix.

All v0.1.0 design questions resolved. Catalog freeze requires the
exhaustive alias-and-prefix collision audit (CI-enforced, per MU-9).
Ready for implementation.
