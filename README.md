# Coheron

[![Crates.io](https://img.shields.io/crates/v/coheron.svg?style=flat-square)](https://crates.io/crates/coheron)
[![Docs.rs](https://img.shields.io/docsrs/coheron?style=flat-square)](https://docs.rs/coheron)
[![License: MIT OR Apache-2.0](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue?style=flat-square)](https://opensource.org/licenses/MIT)
[![CI](https://github.com/Neil-Crago/coheron/actions/workflows/rust.yml/badge.svg)](https://github.com/Neil-Crago/coheron/actions/workflows/rust.yml)

Coheron is a small Rust library for validated belief updates and uncertainty fusion. It is intended
for applications that need explicit, lightweight numeric models without a full probabilistic
programming framework.

## Included models

- `GaussianBelief`: scalar Bayesian updates, simulated observations, and inverse-variance fusion.
- `KalmanBelief`: a constant-velocity position/velocity filter with prediction and measurement
  updates.
- `PolynomialBelief`: polynomial evaluation and online least-squares updates.
- `DirichletBelief`: categorical probabilities, observations, and concentration updates.
- `SemanticBelief` and `SemanticEngine`: experimental application-level semantic-control
  primitives.

All constructors and operations that accept data return a structured `CoheronError` for invalid
values. Public fields remain available for `0.2`, but operations validate them before using them.

## Quick start

```rust
use coheron::{GaussianBelief, GaussianFusion};

fn main() -> coheron::Result<()> {
    let sensors = [
        GaussianBelief::new(0.0, 1.0, 0.0)?,
        GaussianBelief::new(2.0, 0.25, 0.0)?,
    ];

    let fused = GaussianFusion::fuse(&sensors)?;
    assert!((fused.mean - 1.6).abs() < 1e-12);
    assert!((fused.variance - 0.2).abs() < 1e-12);
    Ok(())
}
```

## Sequential Gaussian update

```rust
use coheron::{BeliefTensor, GaussianBelief, Observation};

fn main() -> coheron::Result<()> {
    let mut belief = GaussianBelief::new(20.0, 4.0, 0.0)?;
    belief.update(&Observation {
        signal: 21.5,
        noise: 1.0,
    })?;
    println!("mean={:.3}, variance={:.3}", belief.mean, belief.variance);
    Ok(())
}
```

The root `examples/` directory contains complete Gaussian fusion, Kalman tracking, and categorical
belief programs:

```text
cargo run --example gaussian_fusion
cargo run --example kalman_tracking
cargo run --example categorical_belief
```

## API guarantees

- Inputs must be finite.
- Variances, standard deviations, and Dirichlet concentrations must be positive.
- Fusion requires at least one belief and compatible model dimensions.
- Invalid category observations return an error rather than panicking.
- Random observations can be generated with an application-provided RNG.
- Control and coherence values are bounded scalar summaries, not proof of semantic correctness.

## Status

Version 0.2 prioritizes mathematical clarity, failure behavior, tests, and downstream usability.
The `SemanticBelief`/`SemanticEngine` area remains experimental; the numerical belief models are the
primary production-oriented surface.

See [the semantic notes](docs/semantics.md) for the distinction between numerical behavior and the
research-oriented vocabulary.

### Migrating from 0.1

Version 0.2 intentionally makes invalid input explicit:

- `observe`, `prior`, `update`, `mean`, and `entropy` return `Result`.
- `SemanticEngine::new`, `step`, `push`, and `step_with_control` return `Result`.
- Fusion uses `FusionStrategy` and returns `Result`.
- `GaussianFusion::fuse` replaces the former `BeliefFusion<GaussianBelief>` associated call.
- `EntropyWeightedFusion` is deprecated because its behavior is inverse-variance fusion.

## License

Licensed under either the MIT License or the Apache License 2.0.
