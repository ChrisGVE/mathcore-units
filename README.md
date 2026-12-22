# mathcore-units

Unit and dimension vocabulary for the mathcore/thales ecosystem. The crate holds
data and types only; unit algebra lives in
[mathcore-unitalg](https://github.com/ChrisGVE/mathcore-unitalg).

Specified in `SPECIFICATION.md`. It provides:

- `Dimension`: exponents over eight base dimensions (the seven of the SI, plus
  plane angle)
- `UnitId`: a closed vocabulary of named units
- `catalog`: one `UnitSpec` per unit, with its dimension, system, symbol, names,
  aliases, prefix policy, exact conversion to SI, and the units it is composed of
- `UnitExpression`: a small expression tree for compound units such as m/s
- `ConstantId`: names of physical and mathematical constants, whose values live
  in [mathcore-constants](https://github.com/ChrisGVE/mathcore-constants)
- `Conversion`, `Scale` and `StaticScale`: exact conversion factors, including
  powers of π
- `SiPrefix`: the SI decimal prefixes
- `lookup_alias` and `lookup_with_prefix`: the unit, and the SI prefix, that a
  token such as `km`, `kohm` or `micrometers` stands for
- Serde-capable wire format (opt-in via `serde` feature)
- `no_std + alloc` support (opt in via `default-features = false`)

## Usage

Find the unit a token stands for, and what is known about it:

```rust
use mathcore_units::{catalog, lookup_with_prefix, BaseDim, SiPrefix, System, UnitId};

let (prefix, unit) = lookup_with_prefix("kWh").expect("a unit with a prefix");
assert_eq!((prefix, unit), (Some(SiPrefix::Kilo), UnitId::WattHour));

let spec = catalog::lookup(unit);
assert_eq!(spec.system, System::SI);
assert_eq!(spec.dimension().exponent(BaseDim::Time), -2);
assert_eq!(spec.composition, [(UnitId::Watt, 1), (UnitId::Hour, 1)]);

// The UK and the US gallon differ, so a gallon must say which one it is.
assert_eq!(lookup_with_prefix("gal"), None);
assert_eq!(lookup_with_prefix("gal_us"), Some((None, UnitId::GallonUS)));
```

Conversion factors are exact, powers of π included:

```rust
use mathcore_units::{catalog, Conversion, StaticScale, UnitId};

// A degree is π/180 radians: numerator, denominator, power of ten, power of π.
let scale = StaticScale::new(1, 180, 0, 1);
assert_eq!(catalog::lookup(UnitId::Degree).conversion, Conversion::Linear { scale });
```

Write a compound unit, here m/s, as an expression:

```rust
use mathcore_units::{BinaryOp, UnitExpression, UnitId};

let atom = |id| Box::new(UnitExpression::Atom { id, prefix: None });
let speed = UnitExpression::Binary {
    op: BinaryOp::Div,
    left: atom(UnitId::Meter),
    right: atom(UnitId::Second),
};
```

With the `serde` feature, `speed` is written to JSON as

```json
{
  "kind": "Binary",
  "value": {
    "op": "Div",
    "left": { "kind": "Atom", "value": { "id": "Meter" } },
    "right": { "kind": "Atom", "value": { "id": "Second" } }
  }
}
```

## Status

**Pre-release.** The library implements the whole of the frozen specification.
Nothing is on crates.io yet. Consumers downstream of mathcore-units
(mathcore-constants, mathlex annotations, thales unit propagation) depend on
a stable `0.1.0` and should track the specification before integrating.

## Relationship to thales

This crate is an independent member of the thales family of libraries. Its API is
driven by thales's needs for unit-aware computer algebra, under the thales
v0.10.0 unit-propagation milestone and mathlex's M-R2 annotation work.
Backward compatibility is maintained additively once `0.1.0` ships.

## Install

Not yet published to crates.io. Track this repository for release readiness.

## License

Apache License 2.0. See `LICENSE`.
