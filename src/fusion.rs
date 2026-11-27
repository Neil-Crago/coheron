//! Strategies for combining compatible beliefs.

use crate::beliefs::{DirichletBelief, GaussianBelief, PolynomialBelief};
use crate::error::{CoheronError, Result, finite};
use crate::traits::BeliefTensor;

/// A fallible operation for combining beliefs of the same model.
pub trait FusionStrategy<B: BeliefTensor> {
    fn fuse(&self, beliefs: &[B]) -> Result<B::Posterior>;
    fn name(&self) -> &'static str;
}

fn non_empty<B>(beliefs: &[B]) -> Result<()> {
    if beliefs.is_empty() {
        Err(CoheronError::EmptyBeliefs)
    } else {
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct GaussianFusion;

impl GaussianFusion {
    pub fn fuse(beliefs: &[GaussianBelief]) -> Result<GaussianBelief> {
        non_empty(beliefs)?;
        for belief in beliefs {
            belief.validate()?;
        }

        let total_precision: f64 = beliefs.iter().map(|belief| 1.0 / belief.variance).sum();
        let weighted_mean = beliefs
            .iter()
            .map(|belief| belief.mean / belief.variance)
            .sum::<f64>();
        GaussianBelief::new(weighted_mean / total_precision, 1.0 / total_precision, 0.0)
    }
}

impl FusionStrategy<GaussianBelief> for GaussianFusion {
    fn fuse(&self, beliefs: &[GaussianBelief]) -> Result<GaussianBelief> {
        Self::fuse(beliefs)
    }

    fn name(&self) -> &'static str {
        "GaussianFusion"
    }
}

/// Backwards-compatible name for inverse-variance Gaussian fusion.
#[deprecated(note = "use GaussianFusion; inverse-variance weighting is not entropy weighting")]
#[derive(Debug, Clone, Copy, Default)]
pub struct EntropyWeightedFusion;

#[allow(deprecated)]
impl FusionStrategy<GaussianBelief> for EntropyWeightedFusion {
    fn fuse(&self, beliefs: &[GaussianBelief]) -> Result<GaussianBelief> {
        GaussianFusion::fuse(beliefs)
    }

    fn name(&self) -> &'static str {
        "EntropyWeightedFusion"
    }
}

#[derive(Debug, Clone, Copy)]
pub struct ResonanceModulatedFusion {
    pub resonance_amplitude: f64,
}

impl FusionStrategy<GaussianBelief> for ResonanceModulatedFusion {
    fn fuse(&self, beliefs: &[GaussianBelief]) -> Result<GaussianBelief> {
        finite("resonance_amplitude", self.resonance_amplitude)?;
        non_empty(beliefs)?;
        for belief in beliefs {
            belief.validate()?;
        }

        let count = beliefs.len() as f64;
        let mean = self.resonance_amplitude * beliefs.iter().map(|belief| belief.mean).sum::<f64>()
            / count;
        let variance = self.resonance_amplitude.powi(2)
            * beliefs.iter().map(|belief| belief.variance).sum::<f64>()
            / count.powi(2);
        GaussianBelief::new(mean, variance, 0.0)
    }

    fn name(&self) -> &'static str {
        "ResonanceModulatedFusion"
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct PolynomialFusion;

impl PolynomialFusion {
    pub fn fuse(beliefs: &[PolynomialBelief]) -> Result<PolynomialBelief> {
        non_empty(beliefs)?;
        for belief in beliefs {
            belief.validate()?;
        }
        let dimension = beliefs[0].coeffs.len();
        let mut coeffs = vec![0.0; dimension];
        let mut noise_variance = 0.0;
        for belief in beliefs {
            if belief.coeffs.len() != dimension {
                return Err(CoheronError::DimensionMismatch {
                    parameter: "polynomial coefficients",
                    expected: dimension,
                    actual: belief.coeffs.len(),
                });
            }
            for (index, coefficient) in belief.coeffs.iter().enumerate() {
                coeffs[index] += coefficient;
            }
            noise_variance += belief.noise * belief.noise;
        }
        let count = beliefs.len() as f64;
        for coefficient in &mut coeffs {
            *coefficient /= count;
        }
        PolynomialBelief::new(coeffs, (noise_variance / count.powi(2)).sqrt())
    }
}

impl FusionStrategy<PolynomialBelief> for PolynomialFusion {
    fn fuse(&self, beliefs: &[PolynomialBelief]) -> Result<PolynomialBelief> {
        Self::fuse(beliefs)
    }

    fn name(&self) -> &'static str {
        "PolynomialFusion"
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct DirichletFusion;

impl DirichletFusion {
    /// Balanced pooling that preserves the mean total concentration.
    pub fn fuse(beliefs: &[DirichletBelief]) -> Result<DirichletBelief> {
        non_empty(beliefs)?;
        for belief in beliefs {
            belief.validate()?;
        }
        let dimension = beliefs[0].alpha.len();
        let mut alpha = vec![0.0; dimension];
        for belief in beliefs {
            if belief.alpha.len() != dimension {
                return Err(CoheronError::DimensionMismatch {
                    parameter: "Dirichlet categories",
                    expected: dimension,
                    actual: belief.alpha.len(),
                });
            }
            for (index, concentration) in belief.alpha.iter().enumerate() {
                alpha[index] += concentration;
            }
        }
        let count = beliefs.len() as f64;
        for concentration in &mut alpha {
            *concentration /= count;
        }
        DirichletBelief::new(alpha)
    }
}

impl FusionStrategy<DirichletBelief> for DirichletFusion {
    fn fuse(&self, beliefs: &[DirichletBelief]) -> Result<DirichletBelief> {
        Self::fuse(beliefs)
    }

    fn name(&self) -> &'static str {
        "DirichletFusion"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gaussian_fusion_rejects_empty_input() {
        assert_eq!(GaussianFusion::fuse(&[]), Err(CoheronError::EmptyBeliefs));
    }

    #[test]
    fn gaussian_fusion_uses_inverse_variance_weights() {
        let beliefs = [
            GaussianBelief::new(0.0, 1.0, 0.0).unwrap(),
            GaussianBelief::new(2.0, 0.25, 0.0).unwrap(),
        ];
        let posterior = GaussianFusion::fuse(&beliefs).unwrap();
        assert!((posterior.mean - 1.6).abs() < 1e-12);
        assert!((posterior.variance - 0.2).abs() < 1e-12);
    }

    #[test]
    fn polynomial_fusion_rejects_dimension_mismatches() {
        let beliefs = [
            PolynomialBelief {
                coeffs: vec![1.0],
                noise: 0.1,
            },
            PolynomialBelief {
                coeffs: vec![1.0, 2.0],
                noise: 0.1,
            },
        ];
        assert!(matches!(
            PolynomialFusion::fuse(&beliefs),
            Err(CoheronError::DimensionMismatch { .. })
        ));
    }

    #[test]
    fn dirichlet_fusion_preserves_total_concentration() {
        let beliefs = [
            DirichletBelief::new(vec![2.0, 4.0]).unwrap(),
            DirichletBelief::new(vec![4.0, 2.0]).unwrap(),
        ];
        let posterior = DirichletFusion::fuse(&beliefs).unwrap();
        assert_eq!(posterior.alpha, vec![3.0, 3.0]);
    }
}
