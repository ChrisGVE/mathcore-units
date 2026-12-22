# mathcore-units — Specification

**Version:** 1 (2026-12-22)
**Status:** frozen 2026-12-22, after two audit rounds
**Target release:** v0.1.0
**Crate kind:** data-only (types + catalog + aliases; no algebra)

This document specifies the authoritative contract for `mathcore-units`.
It is frozen: the types, variant names, tokens and wire format described here
change only by the rules of § 9. A defect found before 0.1.0 is released is
corrected here, with the reason recorded in § 11.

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
- The table of SI decimal prefixes.
- Vocabulary audit rules that guarantee zero ambiguity.
- Serde-capable wire format (opt-in feature) for every type that is
  exchanged; catalog types are not (§ 7).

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
// serde: Serialize derived (transparent); Deserialize by hand, see below
pub struct Dimension(BTreeMap<BaseDim, i32>);

impl Dimension {
    pub fn from_exponents(e: impl IntoIterator<Item = (BaseDim, i32)>) -> Self;
    pub fn exponent(&self, base: BaseDim) -> i32;      // 0 when absent
    pub fn iter(&self) -> impl Iterator<Item = (BaseDim, i32)> + '_;
    pub fn is_dimensionless(&self) -> bool;
}
```

Zero-exponent entries are never stored. The map is private so that this
cannot be violated from outside. `from_exponents` adds up repeated bases,
drops zeros, and panics if a final sum is outside the `i32` range, in release
builds too; partial sums do not count. Deserialization drops zeros and rejects a repeated key. Two `Dimension`s are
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
    Imperial,    // UK and US customary; volumes that differ are separate UnitIds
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

**Imperial covers UK and US customary units.** Length and mass units (Foot,
Inch, Yard, Mile, Pound, Ounce) are identical since the 1959 international
agreement and have a single UnitId each. Volume units differ (UK gallon =
4.546 L, US gallon = 3.785 L), so each exists twice and always says which it
is: `GallonUK` and `GallonUS`, and likewise for quart, pint and fluid ounce.
There is no default: a plain `gal` or `gallon` is not a unit, because either
reading would give half the users a wrong volume without an error.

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
    WattHour, AmpereHour, VoltAmpere, Var,   // electrical engineering
    Calorie,                            // thermochemical, 4.184 J
    KilogramForce,                      // standard gravity, exact
    NauticalMile,                       // 1852 m, international
    Knot,                               // nautical mile per hour
    KilometerPerHour,
    Revolution, RevolutionPerMinute,    // angle, rotational speed

    // --- SI-derived legacy (from CGS heritage, still in active use) ---
    Gram,                               // 10⁻³ kg; prefix target for sub-kg masses (mg, μg, ng)
    Dyne, Erg,                          // force, energy — astrophysics/older literature
    Poise, Stokes,                      // dynamic, kinematic viscosity — rheology/petroleum
    Gauss,                              // magnetic flux density — astrophysics pulsar/stellar fields

    // --- Imperial (UK and US customary) ---
    Foot, Inch, Yard, Mile,                      // UK = US, post-1959 agreement
    Pound, Ounce, Slug, Grain,                   // UK = US, post-1959 agreement
    GallonUK, QuartUK, PintUK, FluidOunceUK,     // GallonUK = 4.546 L
    GallonUS, QuartUS, PintUS, FluidOunceUS,     // US customary (GallonUS = 3.785 L)
    DegreeFahrenheit, DegreeRankine,
    FootPound, BritishThermalUnit, Horsepower,
    PoundForce, PoundPerSquareInch, KilopoundPerSquareInch, PoundPerSquareFoot,
    MilePerHour, Acre,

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
compatible release (§ 9). This is non-breaking because the enum is
`#[non_exhaustive]`: a `match` in another crate must have a wildcard arm.
The same holds for every enum marked so in this document. `BaseDim`,
`UnitExpression`, `BinaryOp`, `UnaryOp`, `LogOp` and `LogQuantity` are
deliberately not marked: consumers must handle every case, and adding one is breaking.
Renaming or removing a variant is breaking.

**Naming policy:** CamelCase, English, mathematician-physicist
convention. Avoid abbreviated variant names; abbreviations live in
aliases (§ 6).

### 2.5 `UnitSpec` — static catalog entry

```rust
#[derive(Debug, Clone, Copy)]
#[non_exhaustive]
pub struct UnitSpec {
    pub id: UnitId,
    pub dimension: &'static [(BaseDim, i32)],    // sorted by BaseDim, no zeros
    pub system: System,
    pub canonical_symbol: &'static str,          // e.g. "m", "kg", "N"
    pub names: &'static [&'static str],          // spelled out, e.g. ["meter", "meters", "metre", "metres"]
    pub aliases: &'static [&'static str],        // other symbols, e.g. ["ohm"]; never repeats canonical_symbol
    pub conversion: Conversion,                  // to canonical SI
    pub applies_prefix: PrefixPolicy,
    pub composition: &'static [(UnitId, i32)],   // empty unless composed (§ 2.5.1)
}

impl UnitSpec {
    pub fn dimension(&self) -> Dimension;        // owned form of the slice
    pub fn display_name(&self) -> &'static str;  // names[0]; for human output replace `_` with a space
}
```

Every field is constant data, so the whole catalog is a `static` table
with or without `std`. `UnitSpec` is `Copy` so that the per-category tables
of § 8 can be joined into one at compile time.

**Not serde.** Static catalog entries are Rust-resident; consumers
query via `catalog::lookup(UnitId) -> &'static UnitSpec`.

#### 2.5.1 Composed units

A **composed unit** is a named unit defined as a product of powers of
other named units: the newton is kg·m·s⁻², the watt J·s⁻¹, the
electronvolt e·V. `composition` records that product one step deep, so that
a consumer can show `W = J/s` and not only `W = kg·m²·s⁻³`.

A unit is composed when its definition multiplies at least two units, or
raises one to a power other than 1: the liter (dm³), the US gallon (231 in³)
and the hertz (s⁻¹) are. A unit defined as a multiple of one other unit is
not: the bar, the foot, the curie (3.7 × 10¹⁰ Bq) and the UK gallon
(4.54609 L) have an empty `composition`.

A composed unit equals `k · Π idᵉ` over its composition. The factor `k`
is not stored, because it follows from the scales: the unit's scale divided
by the product of the scales of its parts. For SI derived units k = 1. For
the electronvolt, composed of C·V, k is the elementary charge in coulombs,
1.602176634 × 10⁻¹⁹. Parts carry no prefix, so the erg, defined as dyn·cm, is
recorded as dyn·m with k = 1/100. Output that shows a composition must show k
whenever it is not 1.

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
    ///     x_si = v · reference_scale · base^(x_unit / factor)
    /// where v is the canonical-SI value of the reference unit, or 1 when
    /// there is none. x_si is the quantity named by `quantity`: for `Power`
    /// a power or power ratio, for `Amplitude` an amplitude (pressure,
    /// voltage) or amplitude ratio.
    Logarithmic {
        quantity: LogQuantity,
        reference: Option<UnitId>,     // None = a plain ratio (dB, Np)
        reference_scale: StaticScale,  // level of 0 on the scale, in reference units
        base: LogBase,
        factor: i32,                   // 10 power dB, 20 amplitude dB, 1 neper
    },
    /// Scale equals a constant's value (e.g. the solar mass in kg)
    FromConstant { id: ConstantId },
}

/// What the logarithm is taken of. A power goes with the square of an
/// amplitude.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LogQuantity { Power, Amplitude }

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum LogBase {
    Ten,    // base 10 (all dB variants)
    E,      // base e (Neper)
    Two,    // base 2 (audio / bit-ratio contexts, reserved)
}
```

**Power and amplitude.** The decibel here is a power ratio and the neper an
amplitude ratio, as in the SI Brochure (Table 8, note m). To compare the
two, the amplitude ratio is squared: 1 Np is an amplitude ratio e, a power
ratio e², and therefore 20·log₁₀(e) ≈ 8.686 dB. Without `quantity` the data
could not tell them apart and the result would be wrong by a factor of 2.

**Affine units inside compounds.** The offset applies only to a temperature
standing alone. In a compound such as `W/(m²·°C)` the unit measures a
temperature difference, and only `scale` applies.

**Exact numbers.** Two types carry every scale. They have the same meaning
and differ in where they can live:

```rust
/// Catalog form, constant: (num / den) · 10^exp10 · π^pi, in normal form.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StaticScale { num: i128, den: i128, exp10: i32, pi: i32 }

impl StaticScale {
    /// Brings its input to normal form. Panics on den == 0 and on overflow
    /// of any field, in release builds too. In the catalog a panic is a
    /// compile error.
    pub const fn new(num: i128, den: i128, exp10: i32, pi: i32) -> Self;
    pub const fn num(&self) -> i128;    // and den(), exp10(), pi()
}

/// Computation form, arbitrary precision: ratio · π^pi.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Scale { ratio: BigRational, pi: i32 }

impl Scale {
    /// Reduces the ratio; sets pi to 0 when the ratio is 0. Panics on a zero
    /// denominator.
    pub fn new(ratio: BigRational, pi: i32) -> Self;
    pub fn ratio(&self) -> &BigRational;
    pub fn pi(&self) -> i32;
}
impl From<StaticScale> for Scale { /* exact */ }
```

Normal form of a `StaticScale`: `den > 0`, `gcd(num, den) = 1`, `den`
divisible by neither 2 nor 5, `num` not divisible by 10; zero is 0/1 with
both exponents 0. Every value has exactly one normal form, so the derived
equality compares values. The fields are private to keep it that way.

`BigRational` is `num_rational::BigRational`, the type thales uses, and is
re-exported as `mathcore_units::BigRational`. The power of π is needed because
a degree is π/180 rad and a parsec is 648000/π au: neither is rational, and
rounding them would stop 180° from being exactly π. Every scale in § 5 is
stored exactly. Arithmetic on `Scale` lives in mathcore-unitalg.

The v0.1.0 catalog is covered by Linear / Affine / Logarithmic /
FromConstant. An `Expression`-based escape hatch was considered and
dropped — no current catalog entry requires it, and keeping the set
closed simplifies unitalg's case analysis. If a future catalog entry
genuinely needs symbolic conversion, the Conversion enum gains a
variant in a compatible release (§ 9).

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

The policy decides which prefixes the token lookup of § 6.1 accepts for the
unit.

### 2.8 `UnitExpression` — parallel mini-AST

```rust
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(tag = "kind", content = "value", deny_unknown_fields))]
pub enum UnitExpression {
    /// Leaf: a named unit atom.
    Atom {
        id: UnitId,
        // left out of the output when None; missing and null both read as None
        prefix: Option<SiPrefix>,
    },
    /// Leaf: numeric literal (scale factor in unit arithmetic).
    Literal(Scale),
    /// Binary operator: Mul, Div, Pow, Add, Sub.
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
        // left out of the output when None, like `prefix`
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

`Log` is a logarithm written out inside a unit expression. Its `reference`,
when present, means the argument is divided by exactly one of that unit
before the logarithm is taken. The named logarithmic units are not written
with it: dBm is the atom `DecibelMilliwatt`, and its level of 10⁻³ W comes
from the catalog. For plain log/ln/exp (thermodynamic entropy `k_B ln Ω`,
etc.) `reference` is None.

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
    pub const fn name(self) -> &'static str { /* "quecto", ..., "quetta" */ }
    pub const fn is_power_of_1000(self) -> bool { /* true except Centi/Deci/Deca/Hecto */ }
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
accepted on input; `symbol()` returns the Greek letter U+03BC. In plain ASCII
the prefix is spelled out together with the unit name: `micrometer` (§ 6.1).

Binary prefixes (Kibi/Mebi/…) are NOT included. Removed with infotech
per session 14.

---

## 3. The `Conversion::FromConstant` mechanism

When a unit's scale factor is the value of a physical constant (solar
mass expressed in kilograms), the `Conversion` is `FromConstant { id: ConstantId }`.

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
    VacuumPermeability,      // μ₀ (measured since the 2019 SI redefinition)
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
`ConstantSpec` exposes its unit as a `UnitExpression` (from § 2.8),
NOT as a single `UnitId`. This is required because many constants have
compound units (`G` is m³·kg⁻¹·s⁻², `k_B` is J·K⁻¹, `N_A` is mol⁻¹,
`σ` is W·m⁻²·K⁻⁴). A single `UnitId` cannot express these. The
mathcore-constants spec uses the UnitExpression type from here
without introducing a parallel type. How it stores the unit is its own
decision: a compound `UnitExpression` holds a `Box` and cannot be a field of a
`static` table.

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
Scales that are exact by definition (eV, au, ly) are stored here; measured
values are not. This leaves mathcore-constants free to evolve its value schema independently.

---

## 5. Catalog

The catalog is one static table, read through two functions:

```rust
// module catalog
pub fn all() -> &'static [UnitSpec];                 // in UnitId order
pub fn lookup(id: UnitId) -> &'static UnitSpec;      // total: every UnitId has an entry
```

`UnitId::ALL`, `ConstantId::ALL`, `SiPrefix::ALL` and `BaseDim::ALL` are
constant slices of every variant, in declaration order, so that consumers and
tests can enumerate enums that are `#[non_exhaustive]`.

**System.** Everything in § 5.1 to § 5.4, § 5.5a and § 5.5b is `SI`, including
the steradian. Everything in § 5.5 is `Imperial`. In § 5.6, dBm, dBW and dBSPL
are `SI`; the plain ratios dB and Np are `None`. Everything in § 5.7 is `SI`.
Everything in § 5.8 is `None`.

The symbol column gives `canonical_symbol`. Names and other accepted tokens
are in § 6.2, prefix policies in § 6.4.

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

Steradian is not a base dimension; it has its entry in the next table.

| UnitId | Symbol | Dimension | Conversion |
|---|---|---|---|
| Steradian | sr | empty | Linear { scale: 1 } |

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
| Ohm | Ω | L²·M·T⁻³·I⁻² | V·A⁻¹ | |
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
| Liter | L | L³ | Linear { scale: 10⁻³ }; composed: m³. |
| Minute | min | Time | Linear { scale: 60 } |
| Hour | h | Time | Linear { scale: 3600 } |
| Day | d | Time | Linear { scale: 86400 } |
| Year | yr | Time | Linear { scale: 31557600 } (Julian year exact) |
| Degree | ° | Angle | Linear { scale: π/180 } |
| ArcMinute | ′ | Angle | Linear { scale: π/10800 } |
| ArcSecond | ″ | Angle | Linear { scale: π/648000 } |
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
| Var | var | Power | Linear { scale: 1 }; composed: V·A. Reactive power. |
| Calorie | cal | Energy | Linear { scale: 4.184 } (thermochemical, exact) |
| KilogramForce | kgf | L·M·T⁻² | Linear { scale: 9.80665 } (exact); composed: kg·m·s⁻² |
| NauticalMile | nmi | Length | Linear { scale: 1852 } (exact) |
| Knot | kn | L·T⁻¹ | Linear { scale: 1852/3600 } (exact); composed: nmi·h⁻¹ |
| KilometerPerHour | kph | L·T⁻¹ | Linear { scale: 1000/3600 } (exact); composed: m·h⁻¹, k = 1000 |
| Revolution | rev | Angle | Linear { scale: 2π } (exact) |
| RevolutionPerMinute | rpm | T⁻¹·angle (Time: −1, Angle: 1) | Linear { scale: 2π/60 } (exact); composed: rev·min⁻¹ |

The nautical mile is neither metric nor customary. It is listed here because its
size is a whole number of metres, agreed internationally in 1929, and because the
knot is built on it: both must belong to the same system.

VoltAmpere and Var have the dimension and scale of the watt, and AmpereHour
the dimension of the coulomb. As with Gray and Sievert, they are separate units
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

### 5.5 Imperial (UK and US customary)

Length and mass units are the same in the UK and the US (1959 international
agreement). Volume units differ, and every one names its country (§ 2.3).

| UnitId | Symbol | Dimension | Linear scale → SI canonical |
|---|---|---|---|
| Foot | ft | Length | 0.3048 (exact, UK = US) |
| Inch | in | Length | 0.0254 (exact, UK = US) |
| Yard | yd | Length | 0.9144 (exact, UK = US) |
| Mile | mi | Length | 1609.344 (exact, UK = US statute mile) |
| Pound | lb | Mass | 0.45359237 (exact, UK = US) |
| Ounce | oz | Mass | 0.028349523125 (UK = US avoirdupois) |
| Slug | slug | Mass | 0.45359237 · 9.80665 / 0.3048 (exact, ≈ 14.5939); composed: lbf·s²·ft⁻¹ |
| Grain | gr | Mass | 6.479891e-5 |
| GallonUK | gal_uk | Volume | 4.54609e-3 (exact, **UK gallon**) |
| QuartUK | qt_uk | Volume | 1.1365225e-3 (UK, = ¼ UK gallon) |
| PintUK | pt_uk | Volume | 5.6826125e-4 (UK, = ⅛ UK gallon) |
| FluidOunceUK | floz_uk | Volume | 2.84130625e-5 (UK, = 1/160 UK gallon) |
| GallonUS | gal_us | Volume | 3.785411784e-3 (exact, US); composed: in³, k = 231 |
| QuartUS | qt_us | Volume | 9.46352946e-4 (US) |
| PintUS | pt_us | Volume | 4.73176473e-4 (US) |
| FluidOunceUS | floz_us | Volume | 2.95735295625e-5 (US) |
| DegreeFahrenheit | °F | Temperature | Affine { scale: 5/9, offset: (273.15 - 32·5/9) } |
| DegreeRankine | °R | Temperature | Linear { scale: 5/9 } |
| FootPound | ft_lbf | Energy | 0.3048 · 0.45359237 · 9.80665 (exact, ≈ 1.35582); composed: ft·lbf |
| BritishThermalUnit | BTU | Energy | 1055.05585262 (exact, International Table definition) |
| Horsepower | hp | Power | 550 · 0.3048 · 0.45359237 · 9.80665 (exact, ≈ 745.700; mechanical HP; metric HP differs, not in catalog); composed: ft_lbf·s⁻¹ |
| PoundForce | lbf | L·M·T⁻² | 0.45359237 · 9.80665 (exact, ≈ 4.44822); composed: lb·m·s⁻² |
| PoundPerSquareInch | psi | Pressure | 0.45359237 · 9.80665 / 0.0254² (exact, ≈ 6894.76); composed: lbf·in⁻² |
| KilopoundPerSquareInch | ksi | Pressure | 1000 · 0.45359237 · 9.80665 / 0.0254² (exact); composed: lbf·in⁻², k = 1000 |
| PoundPerSquareFoot | psf | Pressure | 0.45359237 · 9.80665 / 0.3048² (exact, ≈ 47.8803); composed: lbf·ft⁻² |
| Acre | acre | Area | 43560 · 0.3048² (exact, international acre, ≈ 4046.86); composed: ft², k = 43560 |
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

**No default for volumes.** `gal`, `qt`, `pt` and `floz`, and the names
`gallon`, `quart`, `pint` and `fluid_ounce`, resolve to nothing. A default
could be added later in a compatible release; it could never be changed or
removed in one.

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

| UnitId | Symbol | Dimension | quantity | reference | reference_scale | base | factor |
|---|---|---|---|---|---|---|---|
| Decibel | dB | empty | Power | None | 1 | Ten | 10 |
| DecibelMilliwatt | dBm | Power | Power | Watt | 10⁻³ | Ten | 10 |
| DecibelWatt | dBW | Power | Power | Watt | 1 | Ten | 10 |
| DecibelSpl | dBSPL | Pressure | Amplitude | Pascal | 2 × 10⁻⁵ | Ten | 20 |
| Neper | Np | empty | Amplitude | None | 1 | E | 1 |

The dimension is that of the quantity a value converts to, so a level in dBm
converts to a power.

**Note on dB amplitude vs. power:** power dB uses factor 10 (`10 log10(P/P_ref)`);
amplitude dB uses factor 20 (`20 log10(A/A_ref) = 10 log10(A²/A_ref²)`).
A plain `dB` in this catalog is always a power ratio.

### 5.7 Constants-used-as-units

| UnitId | Symbol | Dimension | Conversion |
|---|---|---|---|
| SolarMass | M_sun | Mass | FromConstant { id: SolarMass } |
| EarthMass | M_⊕ | Mass | FromConstant { id: EarthMass } |
| JupiterMass | M_J | Mass | FromConstant { id: JupiterMass } |
| LunarMass | M_☾ | Mass | FromConstant { id: LunarMass } |
| ElectronMass | m_e | Mass | FromConstant { id: ElectronMass } |
| ProtonMass | m_p | Mass | FromConstant { id: ProtonMass } |
| NeutronMass | m_n | Mass | FromConstant { id: NeutronMass } |
| SolarRadius | R_sun | Length | FromConstant { id: SolarRadius } |
| EarthRadius | R_⊕ | Length | FromConstant { id: EarthRadius }; the nominal equatorial radius, which IAU 2015 Resolution B3 prescribes when none is specified |
| SolarLuminosity | L_sun | Power | FromConstant { id: SolarLuminosity } |
| AtomicMassUnit | u | Mass | FromConstant { id: AtomicMassUnit } |

Astronomical/particle-mass symbols use subscripts (`_sun`, `_earth`,
`_e`, `_p`, `_n`) to avoid collision with standalone unit letters or
prefixes. The bare glyphs `☉`, `⊕` and `☾` are not units: each could mean a
mass, a radius or a luminosity.

### 5.8 Dimensionless

| UnitId | Symbol | Dimension | Notes |
|---|---|---|---|
| Count | count | empty | Linear { scale: 1 }; pure counting |
| Percent | % | empty | Linear { scale: 0.01 } |
| PerMille | ‰ | empty | Linear { scale: 0.001 } |
| PartsPerMillion | ppm | empty | Linear { scale: 1e-6 } |
| PartsPerBillion | ppb | empty | Linear { scale: 1e-9 } |

---

## 6. Aliases and the collision audit

### 6.1 Alias lookup

Alias table:

```rust
pub fn lookup_alias(s: &str) -> Option<UnitId>;
pub fn lookup_with_prefix(s: &str) -> Option<(Option<SiPrefix>, UnitId)>;

/// Tokens that name a prefix and a unit together and that steps 3 and 4
/// below do not produce.
pub static PREFIXED_ALIASES: &[(&str, SiPrefix, UnitId)];
```

**Resolution order** (`lookup_with_prefix`):
1. The whole token is a canonical symbol, a name or an alias.
2. The whole token is in `PREFIXED_ALIASES`, which holds:
   - `mas`, `milliarcsecond`, `milliarcseconds`: (Milli, ArcSecond);
   - `μas` with either code point of micro, `microarcsecond`,
     `microarcseconds`: (Micro, ArcSecond);
   - `kilohm`, `kilohms`: (Kilo, Ohm), and `megohm`, `megohms`: (Mega, Ohm),
     the standard spellings, beside the regular `kiloohm` and `megaohm`.

   The arcsecond needs the table because `as` alone is the attosecond. The table
   overrides the policy `None` of ArcSecond.
3. The token is a prefix **symbol** followed by the canonical symbol or an
   alias of a unit whose policy (§ 6.4) admits that prefix: `km`, `kohm`.
4. The token is a prefix **name** followed by a name of such a unit:
   `kilometer`, `micrometers`, `megaelectronvolt`.
5. Otherwise the token is not a valid unit.

Two prefixes are never combined, and a prefix symbol never goes with a spelled
name (`kmeter` is rejected) nor a prefix name with a symbol. `lookup_alias`
performs step 1 only. Matching is case-sensitive. The empty string never
resolves in either function.

**Printing a prefixed unit.** Prefix symbol plus canonical symbol reads back as
the same prefix and unit, with two exceptions that a consumer must observe. A
prefixed ArcSecond is printed `mas` or `μas`. A prefixed AtomicMassUnit is printed
with `Da` (`kDa`, `aDa`), because `au` would read back as the astronomical unit.
One more combination reads back as another unit, but as the same quantity: kilo
with Gram prints `kg`, which is read as Kilogram. It needs no special care.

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

### 6.2 Names and aliases

This table is complete. The canonical symbol of each unit (§ 5) is accepted
too and is not repeated. The first name is the display name, printed with
spaces in place of underscores. No token contains a space or one of the
operators `· * / ^ + - ( )`, because the expression parser splits on them; that
is why `light-year` is not accepted. A string may be both a name and an alias
of the same unit (`ohm`), so that it takes either form of prefix.

| UnitId | Names | Aliases |
|---|---|---|
| Meter | meter, meters, metre, metres | — |
| Kilogram | kilogram, kilograms, kilogramme, kilogrammes | — |
| Second | second, seconds | sec |
| Ampere | ampere, amperes | amp, amps |
| Kelvin | kelvin, kelvins | — |
| Mole | mole, moles | — |
| Candela | candela, candelas | — |
| Radian | radian, radians | — |
| Steradian | steradian, steradians | — |
| Hertz | hertz | — |
| Newton | newton, newtons | — |
| Pascal | pascal, pascals | — |
| Joule | joule, joules | — |
| Watt | watt, watts | — |
| Coulomb | coulomb, coulombs | — |
| Volt | volt, volts | — |
| Farad | farad, farads | — |
| Ohm | ohm, ohms | ohm, Ω |
| Siemens | siemens | — |
| Weber | weber, webers | — |
| Tesla | tesla, teslas | — |
| Henry | henry, henries, henrys | — |
| Lumen | lumen, lumens | — |
| Lux | lux | — |
| Becquerel | becquerel, becquerels | — |
| Gray | gray, grays | — |
| Sievert | sievert, sieverts | — |
| Katal | katal, katals | — |
| DegreeCelsius | celsius, degree_celsius, degrees_celsius | degC, ℃ |
| Liter | liter, liters, litre, litres | l |
| Minute | minute, minutes | — |
| Hour | hour, hours | hr |
| Day | day, days | — |
| Year | year, years | — |
| Degree | degree, degrees | deg |
| ArcMinute | arcminute, arcminutes | arcmin |
| ArcSecond | arcsecond, arcseconds | arcsec |
| Electronvolt | electronvolt, electronvolts | — |
| AstronomicalUnit | astronomical_unit, astronomical_units | AU |
| LightYear | lightyear, lightyears, light_year, light_years | lyr |
| Parsec | parsec, parsecs | — |
| Bar | bar, bars | — |
| Torr | torr | — |
| Atmosphere | atmosphere, atmospheres | — |
| Mmhg | millimeter_of_mercury, millimeters_of_mercury | — |
| Barn | barn, barns | — |
| Jansky | jansky, janskys | — |
| Hectare | hectare, hectares | — |
| Tonne | tonne, tonnes, metric_ton, metric_tons | — |
| WattHour | watt_hour, watt_hours | — |
| AmpereHour | ampere_hour, ampere_hours | — |
| VoltAmpere | volt_ampere, volt_amperes | — |
| Var | var, vars | — |
| Calorie | calorie, calories | — |
| KilogramForce | kilogram_force | — |
| NauticalMile | nautical_mile, nautical_miles | — |
| Knot | knot, knots | — |
| KilometerPerHour | kilometer_per_hour, kilometers_per_hour | — |
| Revolution | revolution, revolutions | — |
| RevolutionPerMinute | revolution_per_minute, revolutions_per_minute | — |
| Gram | gram, grams, gramme, grammes | — |
| Dyne | dyne, dynes | — |
| Erg | erg, ergs | — |
| Poise | poise | — |
| Stokes | stokes | — |
| Gauss | gauss | — |
| Foot | foot, feet | — |
| Inch | inch, inches | — |
| Yard | yard, yards | — |
| Mile | mile, miles | — |
| Pound | pound, pounds | lbs |
| Ounce | ounce, ounces | — |
| Slug | slug, slugs | — |
| Grain | grain, grains | — |
| GallonUK | uk_gallon, uk_gallons, gallon_uk, imperial_gallon, imperial_gallons | uk_gal |
| QuartUK | uk_quart, uk_quarts, quart_uk, imperial_quart, imperial_quarts | uk_qt |
| PintUK | uk_pint, uk_pints, pint_uk, imperial_pint, imperial_pints | uk_pt |
| FluidOunceUK | uk_fluid_ounce, uk_fluid_ounces, fluid_ounce_uk, imperial_fluid_ounce, imperial_fluid_ounces | uk_floz |
| GallonUS | us_gallon, us_gallons, gallon_us | usgal, us_gal |
| QuartUS | us_quart, us_quarts, quart_us | us_qt |
| PintUS | us_pint, us_pints, pint_us | us_pt |
| FluidOunceUS | us_fluid_ounce, us_fluid_ounces, fluid_ounce_us | us_floz |
| DegreeFahrenheit | fahrenheit, degree_fahrenheit, degrees_fahrenheit | degF, ℉ |
| DegreeRankine | rankine, degree_rankine, degrees_rankine | degR |
| FootPound | foot_pound, foot_pounds | ftlbf |
| BritishThermalUnit | british_thermal_unit, british_thermal_units | Btu |
| Horsepower | horsepower | — |
| PoundForce | pound_force, pounds_force | — |
| PoundPerSquareInch | pound_per_square_inch, pounds_per_square_inch | — |
| KilopoundPerSquareInch | kilopound_per_square_inch, kilopounds_per_square_inch | — |
| PoundPerSquareFoot | pound_per_square_foot, pounds_per_square_foot | — |
| MilePerHour | mile_per_hour, miles_per_hour | — |
| Acre | acre, acres | — |
| Carat | carat, carats | — |
| Curie | curie, curies | — |
| Roentgen | roentgen, roentgens | — |
| Decibel | decibel, decibels | — |
| DecibelMilliwatt | decibel_milliwatt, decibel_milliwatts | — |
| DecibelWatt | decibel_watt, decibel_watts | — |
| DecibelSpl | decibel_spl, decibels_spl | dB_SPL |
| Neper | neper, nepers | — |
| SolarMass | solar_mass, solar_masses | M_⊙, M_☉, Msun |
| EarthMass | earth_mass, earth_masses | M_earth |
| JupiterMass | jupiter_mass, jupiter_masses | M_jup |
| LunarMass | lunar_mass, lunar_masses | M_moon, M_☽ |
| ElectronMass | electron_mass, electron_masses | — |
| ProtonMass | proton_mass, proton_masses | — |
| NeutronMass | neutron_mass, neutron_masses | — |
| SolarRadius | solar_radius, solar_radii | R_⊙, R_☉, Rsun |
| EarthRadius | earth_radius, earth_radii | R_earth |
| SolarLuminosity | solar_luminosity, solar_luminosities | L_⊙, L_☉, Lsun |
| AtomicMassUnit | dalton, daltons, atomic_mass_unit, atomic_mass_units | Da, amu |
| Count | count, counts | — |
| Percent | percent | — |
| PerMille | permille, per_mille | — |
| PartsPerMillion | parts_per_million | — |
| PartsPerBillion | parts_per_billion | — |

Code points, where look-alikes exist: micro is U+03BC or U+00B5; the
canonical ohm is the Greek capital omega U+03A9 and the alias listed for it is
OHM SIGN U+2126; arcminute and arcsecond are U+2032 and U+2033; the Sun is
U+2299 or U+2609, the Earth U+2295, the Moon U+263E or U+263D; ℃ and ℉ are
U+2103 and U+2109. The micro prefix never accepts `u`, which is AtomicMassUnit.

### 6.3 Collision audit rules

**Zero-tolerance policy:** before catalog freeze, a comprehensive
audit confirms no ambiguity exists. The audit tests (run in CI):

1. **Uniqueness:** no string is a symbol, name or alias of two different
   units, or appears both there and in `PREFIXED_ALIASES`.
2. **Prefix vs. atom:** a token equal to a prefix symbol is only ever the
   unit of that symbol, or invalid if there is none (`k`, `M`).
3. **Prefix + atom uniqueness:** no token has two readings under steps 3 and
   4 of § 6.1. A token with a reading there that also matches step 1 is listed
   in the table below. A catalog change that fails either test is not made.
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
| `Gs` | (Giga, Second) | Prefix decomp; the gauss is `G` |
| `PS` | (Peta, Siemens) | Prefix decomp; metric horsepower is not in the catalog |
| `db` | (Deci, Barn) | Prefix decomp; the decibel is `dB` |
| `F` | Farad | Bare atom; the degree Fahrenheit is `°F` or `degF` |
| `kt` | (Kilo, Tonne) | Prefix decomp; the knot is `kn` |
| `mb` | (Milli, Barn) | Prefix decomp; the millibar is `mbar` |
| `hbar` | (Hecto, Bar) | Prefix decomp; ℏ is a constant, not a unit |
| `kilogram`, `kilograms`, `kilogramme`, `kilogrammes` | Kilogram | Direct name, over kilo + gram; same quantity |
| `gal`, `qt`, `pt`, `floz` | (reject) | UK and US sizes differ; write `gal_uk` or `gal_us` |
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
| `SiDecimal` | Meter, Second, Ampere, Kelvin, Mole, Candela, Radian, Steradian; all of § 5.2 except DegreeCelsius; Liter, Electronvolt, Bar, Torr, Barn, Jansky, WattHour, AmpereHour, VoltAmpere, Var, Calorie; all of § 5.4; Curie, Roentgen; AtomicMassUnit |
| `SiMultiples` | Year, LightYear, Parsec, Tonne |
| `None` | Kilogram, DegreeCelsius, Minute, Hour, Day, Degree, ArcMinute, ArcSecond, AstronomicalUnit, Atmosphere, Mmhg, Hectare, KilogramForce, NauticalMile, Knot, KilometerPerHour, Revolution, RevolutionPerMinute; all of § 5.5, § 5.5a and § 5.6; all of § 5.7 except AtomicMassUnit; all of § 5.8 |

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
  System, UnitId, ConstantId, SiPrefix, BinaryOp, UnaryOp and LogOp.
- `UnitExpression`, the one enum that carries data, uses
  `#[serde(tag = "kind", content = "value", deny_unknown_fields)]`.

`Dimension` is an object of non-zero exponents (§ 2.2). `Scale` is an object
with the ratio as a string in lowest terms and the power of π, which is left
out when zero: `{"ratio": "1/180", "pi": 1}`, `{"ratio": "1000"}`. A string
keeps arbitrary precision, which JSON numbers do not. It has the form
`-?[0-9]+(/[0-9]+)?` and nothing else is accepted. A ratio that is not in
lowest terms is reduced on reading; a zero denominator is an error. A missing
`pi` and a `pi` of 0 both read as 0; a null `pi` is an error.

- `prefix` and `reference` are left out when `None`; missing and null both
  read as `None`.
- An unknown field, a repeated field or a repeated dimension is an error, so
  that a misspelled `prefix` is not silently dropped.
- The forms shown here are the contract. A reader built on serde's derives also
  takes a few equivalent spellings, such as `{"Meter": null}` for `"Meter"`. They are
  never written, and a later release may refuse them.
- Reading checks form, not sense: a prefix the unit does not admit is read
  without complaint, and rejecting it is up to mathcore-unitalg.
- An older reader rejects a variant added later (`unknown variant`), so the
  reading side must be at least as new as the writing side.
- A reader may limit how deep an expression nests. `serde_json` refuses more than
  128 levels by default, which is about 60 nested operators, although it writes
  deeper ones. A product of many units is better built as a balanced tree than
  as a chain.
- The format needs a self-describing serializer such as JSON. Compact formats
  such as postcard cannot read a tagged enum.
- Catalog types (`UnitSpec`, `Conversion`, `StaticScale`, `LogBase`,
  `LogQuantity`, `PrefixPolicy`) are not serialized.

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
│   ├── macros.rs                     # enum + its ALL slice from one list
│   ├── dimension.rs                  # BaseDim, Dimension
│   ├── system.rs                     # System
│   ├── unit_id.rs                    # UnitId (full enum)
│   ├── prefix.rs                     # SiPrefix + PrefixPolicy
│   ├── scale.rs                      # StaticScale, Scale
│   ├── conversion.rs                 # Conversion, LogBase, LogQuantity
│   ├── constant_id.rs                # ConstantId
│   ├── unit_expression.rs            # UnitExpression, BinaryOp, UnaryOp, LogOp
│   ├── catalog/
│   │   ├── mod.rs                    # master lookup functions
│   │   ├── unit_spec.rs              # UnitSpec
│   │   ├── dimensions.rs             # dimensions shared by several entries
│   │   ├── si_base.rs                # 7 SI base + radian
│   │   ├── si_derived.rs             # Hz, N, J, W, V, …, °C (§ 5.2)
│   │   ├── si_additional.rs          # liter, minute, hour, eV, bar, … (§ 5.3)
│   │   ├── si_legacy.rs              # Gram, Dyne, Erg, Gauss, Poise, Stokes (CGS heritage)
│   │   ├── imperial.rs               # UK and US customary
│   │   ├── specialty.rs              # Curie, Roentgen, Carat
│   │   ├── logarithmic.rs            # dB family + Neper
│   │   ├── constants_as_units.rs     # SolarMass, ElectronMass, …
│   │   └── dimensionless.rs          # Count, %, ‰, ppm, ppb, sr
│   └── alias.rs                      # alias + prefix decomposition
└── tests/
    ├── (one file per type)           # dimension.rs, scale.rs, prefix.rs, …
    ├── alias_collision_audit.rs      # CI-gated: zero ambiguity
    ├── serde_roundtrip.rs            # both directions against the fixtures (§ 7)
    ├── serde_roundtrip/refusal.rs    # rejection of malformed input (§ 7)
    ├── fixtures/wire/*.json          # golden wire fixtures, covering every variant
    ├── composition.rs                # § 2.5.1 rules
    ├── catalog_coverage.rs           # one UnitSpec per UnitId; exact scales
    ├── catalog_names.rs              # symbols, names and aliases (§§ 5, 6.2)
    └── exact_decimal/mod.rs          # exact expected values for the catalog tests
```

**Public paths.** Every type is exported at the crate root
(`mathcore_units::UnitId`), as are `lookup_alias`, `lookup_with_prefix` and
`PREFIXED_ALIASES`. The only public module is `catalog`, with `all` and
`lookup`. The other modules are private.

Each enum with an `ALL` slice is generated, together with the slice, from one
list of variants by a private macro (`src/macros.rs`). The slice therefore cannot
miss a variant, and no test inside the crate is needed for it.

---

## 9. Versioning

- v0.1.0 ships with the types defined here + the full catalog.
- The rules follow Cargo, for which 0.1 and 0.2 are incompatible. While the
  crate is at 0.x, additions ship as 0.1.z and anything breaking ships as
  0.(y+1).0, coordinated with thales. Shipping an addition as 0.2.0 would give
  consumers two different `UnitId` types.
- Additions: a variant of any `#[non_exhaustive]` enum, a field of
  `UnitSpec`, a name or an alias, a prefix newly admitted for a unit. A new token
  must not already resolve to something else, through a prefix included.
- Corrections: a scale, offset or dimension that contradicts the unit's
  definition is a bug, fixed in 0.1.z and named in the changelog.
- Breaking: renaming or removing a variant, a name or an alias; changing what
  a token resolves to, a canonical symbol, a display name or a unit's system;
  refusing a prefix that was admitted; any wire-format change; moving to an incompatible
  release of num-rational, whose `BigRational` is part of the API.
- Not part of the contract: the numeric value of a variant (`UnitId::Meter as
  usize`), the order that `Ord` gives the variants, and positions in
  `catalog::all()` and the `ALL` slices. An addition may land in the middle.
- Feature flags:
  - `default = ["std"]`
  - `std = ["num-rational/std", "serde?/std"]`. The crate itself needs only
    `alloc`; the `?` keeps serde out of builds that did not ask for it.
  - `serde = ["dep:serde"]`.
- Dependencies: `num-rational` with `default-features = false, features =
  ["num-bigint"]`; `serde`, optional, with `default-features = false,
  features = ["derive", "alloc"]`.

---

## 10. Requirements summary (MU-1..MU-N)

| ID | Requirement | Severity |
|---|---|---|
| MU-1 | 8-dimension BaseDim enum (7 SI + angle); solid_angle NOT a base dim | Blocker |
| MU-2 | Dimension as sparse BTreeMap<BaseDim, i32> with zero-omission | Blocker |
| MU-3 | 3-entry System enum (SI / Imperial / None); MKS, CGS, Natural, Planck not as Systems | Blocker |
| MU-4 | UnitId enum, `#[non_exhaustive]`, serialized as its variant name | Blocker |
| MU-5 | Catalog: SI base + SI derived named + SI-derived additional + SI-derived legacy (CGS heritage) + Imperial (UK and US customary) + mass, radiation and logarithmic units + constants-as-units + dimensionless; every field of every entry has a stated value | Blocker |
| MU-6 | Conversion enum with 4 variants: Linear / Affine / Logarithmic / FromConstant; every scale exact, including powers of π | Blocker |
| MU-7 | ConstantId enum (ID-only, values in mathcore-constants) | Blocker |
| MU-8 | UnitExpression parallel mini-AST with restricted operators (no trig, no calculus, no relation); `+` and `−` carry dimension-unification semantics, not pointwise arithmetic | Blocker |
| MU-9 | Exhaustive alias + prefix-decomposition audit with zero ambiguity, CI-enforced | Blocker |
| MU-10 | Case-sensitive tokenization; a single letter is a unit (T = Tesla, G = Gauss) or invalid (`c`, `k`), never a prefix; prefixes compose only with a companion atom | Blocker |
| MU-11 | serde wire format stable for v0.x; golden fixtures per variant | Required |
| MU-12 | `no_std + alloc` support behind feature flag | Required |
| MU-13 | No unit algebra: only data, types, token lookup, and bringing scales and dimensions to normal form | Required |
| MU-14 | Documentation coverage: README + this SPECIFICATION, whose § 7 is the wire-format contract | Required |
| MU-15 | Unicode glyph aliases always-on (µ, Ω, M_⊙, R_⊕, M_☾, etc.); no feature flag | Required |
| MU-16 | Imperial volume units exist as explicit UK and US variants (`GallonUK`, `GallonUS`; same for quart, pint, fluid ounce); the plain symbols and names are rejected | Required |
| MU-17 | Composed units record their composition; the four rules of § 2.5.1 hold | Blocker |
| MU-18 | The catalog is a `static` table of constant data, identical with and without `std` | Blocker |
| MU-19 | Every catalog entry states a prefix policy; `kpc`, `Mpc`, `Gyr`, `kWh`, `mas`, `kilohm`, `micrometer` resolve, `kkg`, `kmeter` do not | Required |
| MU-20 | `Conversion::Logarithmic` states power or amplitude; 1 Np is 20·log₁₀(e) dB | Blocker |
| MU-21 | Every enum with an `ALL` slice lists all its variants, and `catalog::all()` has one entry per `UnitId` | Required |

---

## 11. Resolved decisions

Decisions confirmed during spec review (2026-04-22):

1. **Solid angle dropped** as a base dimension. Steradian remains as
   a dimensionless named unit in the catalog.
2. **Infotech dropped entirely.** No bit / byte / flops / ips / MTBF
   in v0.1.0. No digital-SNR dB variants either: the family is the plain
   ratios dB and Np and the physical references dBm, dBW and dBSPL.
3. **`SiDecimalRestricted` ships** as an opt-in PrefixPolicy value.
   Default remains `SiDecimal`. Style-strict consumers can select
   power-of-3-only prefix admission.
4. **Unicode aliases always-on.** No feature flag for alias availability.
5. **`Conversion::Expression` dropped.** Conversion enum closes at 4
   variants. Escape hatch reintroduced in a later release if a
   real use case surfaces.
6. **CGS dropped as a System.** Still-relevant units (Gram, Dyne,
   Erg, Poise, Stokes, Gauss) retained as SI-derived legacy entries.
   Obsolete EM variants (StatVolt / StatCoulomb / StatAmpere /
   Oersted / Maxwell / abampere-abvolt) removed from UnitId entirely.
7. **Imperial is not a default for volumes.** Length and mass UK = US
   (post-1959 international agreement); volume units exist as separate UK and
   US UnitIds. The UK default first chosen here was dropped on 2026-12-22 by
   Chris: plain `gal` is rejected.
8. **MKS, Natural, Planck dropped as Systems.** MKS was pre-SI,
   absorbed. Natural's only practical-use unit (eV) is an SI-derived
   energy entry. Planck units are deferred to a future catalog
   addition, not v0.1.0 scope.
9. **Rad (radiation absorbed dose) dropped.** Alias `rad` collides with
   Radian. Gray (Gy, SI) covers the same quantity. Obsolete.
10. **Rem dropped.** Sievert (Sv, SI) replaces. Obsolete.
11. **Micro prefix requires `μ` or `µ`.** ASCII `u` is AtomicMassUnit
    (AMU) only. Plain-text Micro input uses `μ`/`µ` directly, or the
    user spells it out (`micrometer`).
12. **`gr` = Grain (imperial) only.** Never accepted as Gram
    abbreviation. Gram is `g`.
13. **Carat added.** Metric carat (ISO), 200 mg exactly, alias `ct`.
    No collision: Tonne admits no centi.
14. **Composed units are first-class.** The catalog records what each one is
    a product of (§ 2.5.1). Added because they are in everyday use: Wh, Ah,
    VA, var, kgf, kn, kph, rpm, lbf, psi, ksi, psf, mph, acre; and beside them
    the plain units cal and rev.
15. **Scales are exact, with a power of π.** `Scale` and `StaticScale`
    replace the unnamed `Rational` (issue 1).
16. **The catalog is constant data** (issue 2), and `Dimension` keeps its map
    private.
17. **Extensible enums are `#[non_exhaustive]`** (issue 3).
18. **Enums without data serialize as strings** (issue 4).
19. **Every unit has a prefix policy**, with `SiMultiples` added and the
    unused `Binary` removed (issue 5). This replaces the earlier rule that
    parsec, light-year and year take no prefix.
20. **Logarithmic units state power or amplitude**, so that neper and decibel
    convert correctly into each other.
21. **Every unit is accepted by its English name**, singular and plural, and
    prefix names combine with those names.
22. **Additions are 0.1.z releases**, following Cargo's compatibility rule.
23. **The nautical mile belongs to SI, not Imperial**, so that it shares a system
    with the knot.
24. **`ALL` slices are generated with their enum**, instead of being checked by a
    test inside the crate. Tests live in `tests/` only.
25. **Kilo with Gram prints as `kg`** and reads back as Kilogram. § 6.1 listed two
    exceptions to the round trip and left this one out, although § 6.3 has it;
    found by the exhaustive test of the round trip.
