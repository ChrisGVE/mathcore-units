# mathcore-units

Unit and dimension vocabulary for the mathcore/thales ecosystem. The crate holds
data and types only; unit algebra lives in
[mathcore-unitalg](https://github.com/ChrisGVE/mathcore-unitalg).

Specified in `SPECIFICATION.md`. Implemented so far:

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

## Status

**Pre-release.** The specification is frozen and the library is being built to it.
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
