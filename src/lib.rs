//! Lightweight, validated belief representations and fusion strategies.
//!
//! Coheron focuses on small numeric models rather than a general-purpose inference framework.
//! Constructors and operations return [`CoheronError`] for invalid model state.

pub mod beliefs;
pub mod engine;
pub mod error;
pub mod fusion;
pub mod structs;
pub mod traits;

pub use beliefs::{
    CategoryObservation, DirichletBelief, GaussianBelief, KalmanBelief, KalmanObservation,
    Observation, PolyObservation, PolynomialBelief, SemanticBelief, SemanticObservation,
};
pub use engine::SemanticEngine;
pub use error::{CoheronError, Result};
#[allow(deprecated)]
pub use fusion::EntropyWeightedFusion;
pub use fusion::{
    DirichletFusion, FusionStrategy, GaussianFusion, PolynomialFusion, ResonanceModulatedFusion,
};
pub use structs::{ControlLaw, SemanticState};
pub use traits::{BeliefTensor, GradientToObservation};
