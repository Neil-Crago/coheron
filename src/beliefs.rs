//! Belief representations for scalar, categorical, and state-space uncertainty.

use rand::Rng;

use crate::error::{CoheronError, Result, finite, non_negative, positive};
use crate::traits::BeliefTensor;

fn standard_normal(rng: &mut impl Rng) -> f64 {
    let u1 = rng.random::<f64>().max(f64::MIN_POSITIVE);
    let u2 = rng.random::<f64>();
    (-2.0 * u1.ln()).sqrt() * (2.0 * std::f64::consts::PI * u2).cos()
}

/// A scalar Gaussian state with a one-step drift prediction.
#[derive(Debug, Clone, PartialEq)]
pub struct GaussianBelief {
    pub mean: f64,
    pub variance: f64,
    pub drift: f64,
}

impl GaussianBelief {
    pub fn new(mean: f64, variance: f64, drift: f64) -> Result<Self> {
        let belief = Self {
            mean,
            variance,
            drift,
        };
        belief.validate()?;
        Ok(belief)
    }

    pub fn observe_with_rng(&self, rng: &mut impl Rng) -> Result<Observation> {
        self.validate()?;
        let signal = self.mean + self.drift + self.variance.sqrt() * standard_normal(rng);
        finite("observation.signal", signal)?;
        Ok(Observation {
            signal,
            noise: self.variance,
        })
    }
}

/// A scalar measurement and its variance.
#[derive(Debug, Clone, PartialEq)]
pub struct Observation {
    pub signal: f64,
    pub noise: f64,
}

impl BeliefTensor for GaussianBelief {
    type State = f64;
    type Observation = Observation;
    type Posterior = Self;

    fn validate(&self) -> Result<()> {
        finite("mean", self.mean)?;
        positive("variance", self.variance)?;
        finite("drift", self.drift)
    }

    fn observe(&self) -> Result<Self::Observation> {
        self.observe_with_rng(&mut rand::rng())
    }

    fn prior(&self) -> Result<Self::Posterior> {
        self.validate()?;
        Ok(self.clone())
    }

    fn update(&mut self, observation: &Self::Observation) -> Result<()> {
        self.validate()?;
        finite("observation.signal", observation.signal)?;
        positive("observation.noise", observation.noise)?;

        let gain = self.variance / (self.variance + observation.noise);
        let updated = Self::new(
            self.mean + gain * (observation.signal - self.mean),
            self.variance * (1.0 - gain),
            self.drift,
        )?;
        *self = updated;
        Ok(())
    }

    fn entropy(&self) -> Result<f64> {
        self.validate()?;
        Ok(0.5 * (2.0 * std::f64::consts::PI * std::f64::consts::E * self.variance).ln())
    }

    fn mean(&self) -> Result<f64> {
        self.validate()?;
        Ok(self.mean)
    }
}

/// A constant-velocity Kalman state: `[position, velocity]`.
#[derive(Debug, Clone, PartialEq)]
pub struct KalmanBelief {
    pub state: [f64; 2],
    pub covariance: [[f64; 2]; 2],
    pub process_noise: f64,
    pub measurement_noise: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct KalmanObservation {
    pub measurement: f64,
}

impl KalmanBelief {
    pub fn new(
        state: [f64; 2],
        covariance: [[f64; 2]; 2],
        process_noise: f64,
        measurement_noise: f64,
    ) -> Result<Self> {
        let belief = Self {
            state,
            covariance,
            process_noise,
            measurement_noise,
        };
        belief.validate()?;
        Ok(belief)
    }

    pub fn observe_with_rng(&self, rng: &mut impl Rng) -> Result<KalmanObservation> {
        self.validate()?;
        let measurement = self.state[0] + self.measurement_noise.sqrt() * standard_normal(rng);
        finite("observation.measurement", measurement)?;
        Ok(KalmanObservation { measurement })
    }

    pub fn predict(&mut self, delta_time: f64) -> Result<()> {
        self.validate()?;
        positive("delta_time", delta_time)?;

        let dt = delta_time;
        let p = self.covariance;
        let state = [self.state[0] + dt * self.state[1], self.state[1]];

        let mut covariance = [
            [
                p[0][0] + dt * (p[0][1] + p[1][0]) + dt * dt * p[1][1],
                p[0][1] + dt * p[1][1],
            ],
            [p[1][0] + dt * p[1][1], p[1][1]],
        ];
        let noise = self.process_noise;
        covariance[0][0] += noise * dt.powi(3) / 3.0;
        covariance[0][1] += noise * dt * dt / 2.0;
        covariance[1][0] += noise * dt * dt / 2.0;
        covariance[1][1] += noise * dt;
        let predicted = Self::new(
            state,
            covariance,
            self.process_noise,
            self.measurement_noise,
        )?;
        *self = predicted;
        Ok(())
    }
}

impl BeliefTensor for KalmanBelief {
    type State = [f64; 2];
    type Observation = KalmanObservation;
    type Posterior = Self;

    fn validate(&self) -> Result<()> {
        for (index, value) in self.state.into_iter().enumerate() {
            finite(
                match index {
                    0 => "state.position",
                    _ => "state.velocity",
                },
                value,
            )?;
        }
        for row in self.covariance {
            for value in row {
                finite("covariance", value)?;
            }
        }
        positive("covariance.position_variance", self.covariance[0][0])?;
        positive("covariance.velocity_variance", self.covariance[1][1])?;
        let determinant = self.covariance[0][0] * self.covariance[1][1]
            - self.covariance[0][1] * self.covariance[1][0];
        positive("covariance.determinant", determinant)?;
        if (self.covariance[0][1] - self.covariance[1][0]).abs() > 1e-12 {
            return Err(CoheronError::InvalidValue {
                parameter: "covariance.symmetry",
                value: self.covariance[0][1] - self.covariance[1][0],
            });
        }
        non_negative("process_noise", self.process_noise)?;
        positive("measurement_noise", self.measurement_noise)
    }

    fn observe(&self) -> Result<Self::Observation> {
        self.observe_with_rng(&mut rand::rng())
    }

    fn prior(&self) -> Result<Self::Posterior> {
        self.validate()?;
        Ok(self.clone())
    }

    fn update(&mut self, observation: &Self::Observation) -> Result<()> {
        self.validate()?;
        finite("observation.measurement", observation.measurement)?;

        let innovation_variance = self.covariance[0][0] + self.measurement_noise;
        let gain = [
            self.covariance[0][0] / innovation_variance,
            self.covariance[1][0] / innovation_variance,
        ];
        let innovation = observation.measurement - self.state[0];
        let mut state = self.state;
        state[0] += gain[0] * innovation;
        state[1] += gain[1] * innovation;

        let a = 1.0 - gain[0];
        let old = self.covariance;
        let mut covariance = [
            [
                a * a * old[0][0] + gain[0] * gain[0] * self.measurement_noise,
                a * (-gain[1] * old[0][0] + old[0][1]) + gain[0] * gain[1] * self.measurement_noise,
            ],
            [0.0, 0.0],
        ];
        covariance[1][0] = covariance[0][1];
        covariance[1][1] = gain[1] * gain[1] * old[0][0] - 2.0 * gain[1] * old[1][0]
            + old[1][1]
            + gain[1] * gain[1] * self.measurement_noise;
        let updated = Self::new(
            state,
            covariance,
            self.process_noise,
            self.measurement_noise,
        )?;
        *self = updated;
        Ok(())
    }

    fn entropy(&self) -> Result<f64> {
        self.validate()?;
        let determinant = self.covariance[0][0] * self.covariance[1][1]
            - self.covariance[0][1] * self.covariance[1][0];
        Ok(1.0 + ((2.0 * std::f64::consts::PI).powi(2) * determinant).ln() / 2.0)
    }

    fn mean(&self) -> Result<f64> {
        self.validate()?;
        Ok(self.state[0])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gaussian_update_applies_kalman_gain() {
        let mut belief = GaussianBelief::new(0.0, 1.0, 0.0).unwrap();
        belief
            .update(&Observation {
                signal: 2.0,
                noise: 1.0,
            })
            .unwrap();
        assert!((belief.mean - 1.0).abs() < 1e-12);
        assert!((belief.variance - 0.5).abs() < 1e-12);
    }

    #[test]
    fn gaussian_entropy_matches_normal_entropy() {
        let belief = GaussianBelief::new(0.0, 1.0, 0.0).unwrap();
        assert!((belief.entropy().unwrap() - 1.4189385332046727).abs() < 1e-12);
    }

    #[test]
    fn gaussian_validation_rejects_non_positive_variance() {
        assert!(GaussianBelief::new(0.0, 0.0, 0.0).is_err());
        assert!(GaussianBelief::new(0.0, f64::NAN, 0.0).is_err());
    }

    #[test]
    fn kalman_update_corrects_position_and_velocity() {
        let mut belief = KalmanBelief {
            state: [0.0, 1.0],
            covariance: [[1.0, 0.25], [0.25, 1.0]],
            process_noise: 0.1,
            measurement_noise: 1.0,
        };
        belief
            .update(&KalmanObservation { measurement: 2.0 })
            .unwrap();
        assert!((belief.state[0] - 1.0).abs() < 1e-12);
        assert!((belief.state[1] - 1.25).abs() < 1e-12);
        assert!((belief.covariance[0][0] - 0.5).abs() < 1e-12);
        assert!((belief.covariance[1][1] - 0.96875).abs() < 1e-12);
        assert_eq!(belief.covariance[0][1], belief.covariance[1][0]);
    }

    #[test]
    fn polynomial_update_uses_prediction_residual() {
        let mut belief = PolynomialBelief {
            coeffs: vec![1.0, 1.0],
            noise: 0.1,
        };
        belief
            .update_with_learning_rate(
                &PolyObservation {
                    input: 2.0,
                    output: 5.0,
                },
                0.1,
            )
            .unwrap();
        assert!((belief.coeffs[0] - 1.2).abs() < 1e-12);
        assert!((belief.coeffs[1] - 1.4).abs() < 1e-12);
    }

    #[test]
    fn dirichlet_observation_updates_in_range_category() {
        let mut belief = DirichletBelief::new(vec![1.0, 2.0]).unwrap();
        belief.update(&CategoryObservation { category: 1 }).unwrap();
        assert_eq!(belief.alpha, vec![1.0, 3.0]);
        assert!(belief.update(&CategoryObservation { category: 2 }).is_err());
    }

    #[test]
    fn dirichlet_probabilities_are_normalized() {
        let belief = DirichletBelief::new(vec![1.0, 2.0, 3.0]).unwrap();
        let probabilities = belief.probabilities().unwrap();
        assert!((probabilities.iter().sum::<f64>() - 1.0).abs() < 1e-12);
        assert!((belief.entropy().unwrap() - 1.0114042647073516).abs() < 1e-12);
    }
}

/// Polynomial coefficients ordered from constant term upward.
#[derive(Debug, Clone, PartialEq)]
pub struct PolynomialBelief {
    pub coeffs: Vec<f64>,
    pub noise: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PolyObservation {
    pub input: f64,
    pub output: f64,
}

impl PolynomialBelief {
    pub fn new(coeffs: Vec<f64>, noise: f64) -> Result<Self> {
        let belief = Self { coeffs, noise };
        belief.validate()?;
        Ok(belief)
    }

    pub fn evaluate(&self, input: f64) -> Result<f64> {
        self.validate()?;
        finite("input", input)?;
        Ok(self
            .coeffs
            .iter()
            .enumerate()
            .map(|(index, coefficient)| coefficient * input.powi(index as i32))
            .sum())
    }

    pub fn observe_with_rng(&self, rng: &mut impl Rng) -> Result<PolyObservation> {
        self.validate()?;
        let input = rng.random();
        let output = self.evaluate(input)? + self.noise * standard_normal(rng);
        finite("observation.output", output)?;
        Ok(PolyObservation { input, output })
    }

    pub fn update_with_learning_rate(
        &mut self,
        observation: &PolyObservation,
        learning_rate: f64,
    ) -> Result<()> {
        self.validate()?;
        finite("observation.input", observation.input)?;
        finite("observation.output", observation.output)?;
        positive("learning_rate", learning_rate)?;
        let prediction = self.evaluate(observation.input)?;
        let residual = observation.output - prediction;
        let mut updated = self.clone();
        for (index, coefficient) in updated.coeffs.iter_mut().enumerate() {
            *coefficient += learning_rate * residual * observation.input.powi(index as i32);
        }
        updated.validate()?;
        *self = updated;
        Ok(())
    }
}

impl BeliefTensor for PolynomialBelief {
    type State = Vec<f64>;
    type Observation = PolyObservation;
    type Posterior = Self;

    fn validate(&self) -> Result<()> {
        for coefficient in &self.coeffs {
            finite("coefficient", *coefficient)?;
        }
        positive("noise", self.noise)
    }

    fn observe(&self) -> Result<Self::Observation> {
        self.observe_with_rng(&mut rand::rng())
    }

    fn prior(&self) -> Result<Self::Posterior> {
        self.validate()?;
        Ok(self.clone())
    }

    fn update(&mut self, observation: &Self::Observation) -> Result<()> {
        self.update_with_learning_rate(observation, 0.01)
    }

    fn entropy(&self) -> Result<f64> {
        self.validate()?;
        Ok(0.5 * (2.0 * std::f64::consts::PI * std::f64::consts::E * self.noise.powi(2)).ln())
    }

    fn mean(&self) -> Result<f64> {
        self.validate()?;
        Ok(self.coeffs.first().copied().unwrap_or(0.0))
    }
}

/// A Dirichlet distribution over mutually exclusive categories.
#[derive(Debug, Clone, PartialEq)]
pub struct DirichletBelief {
    pub alpha: Vec<f64>,
}

impl DirichletBelief {
    pub fn new(alpha: Vec<f64>) -> Result<Self> {
        let belief = Self { alpha };
        belief.validate()?;
        Ok(belief)
    }

    pub fn probabilities(&self) -> Result<Vec<f64>> {
        self.validate()?;
        let total: f64 = self.alpha.iter().sum();
        positive("alpha.total", total)?;
        Ok(self.alpha.iter().map(|value| value / total).collect())
    }

    pub fn observe_with_rng(&self, rng: &mut impl Rng) -> Result<CategoryObservation> {
        let probabilities = self.probabilities()?;
        let draw = rng.random::<f64>();
        let mut cumulative = 0.0;
        for (category, probability) in probabilities.into_iter().enumerate() {
            cumulative += probability;
            if draw < cumulative {
                return Ok(CategoryObservation { category });
            }
        }
        Ok(CategoryObservation {
            category: self.alpha.len() - 1,
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CategoryObservation {
    pub category: usize,
}

impl BeliefTensor for DirichletBelief {
    type State = Vec<f64>;
    type Observation = CategoryObservation;
    type Posterior = Self;

    fn validate(&self) -> Result<()> {
        if self.alpha.is_empty() {
            return Err(CoheronError::EmptyCategories);
        }
        for concentration in &self.alpha {
            positive("alpha", *concentration)?;
        }
        Ok(())
    }

    fn observe(&self) -> Result<Self::Observation> {
        self.observe_with_rng(&mut rand::rng())
    }

    fn prior(&self) -> Result<Self::Posterior> {
        self.validate()?;
        Ok(self.clone())
    }

    fn update(&mut self, observation: &Self::Observation) -> Result<()> {
        self.validate()?;
        let category_count = self.alpha.len();
        let concentration =
            self.alpha
                .get_mut(observation.category)
                .ok_or(CoheronError::CategoryOutOfRange {
                    category: observation.category,
                    category_count,
                })?;
        *concentration += 1.0;
        Ok(())
    }

    fn entropy(&self) -> Result<f64> {
        Ok(self
            .probabilities()?
            .into_iter()
            .map(|probability| -probability * probability.ln())
            .sum())
    }

    fn mean(&self) -> Result<f64> {
        Ok(self.probabilities()?.into_iter().fold(0.0, f64::max))
    }
}

/// An application-defined semantic state with bounded confidence.
#[derive(Debug, Clone, PartialEq)]
pub struct SemanticBelief<T> {
    pub state: T,
    pub confidence: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SemanticObservation<T> {
    pub signal: T,
}

impl<T> SemanticBelief<T> {
    pub fn new(state: T, confidence: f64) -> Result<Self> {
        let belief = Self { state, confidence };
        finite("confidence", confidence)?;
        if !(0.0..=1.0).contains(&confidence) {
            return Err(CoheronError::InvalidValue {
                parameter: "confidence",
                value: confidence,
            });
        }
        Ok(belief)
    }
}

impl<T: Clone> BeliefTensor for SemanticBelief<T> {
    type State = T;
    type Observation = SemanticObservation<T>;
    type Posterior = Self;

    fn validate(&self) -> Result<()> {
        Self::new(self.state.clone(), self.confidence).map(|_| ())
    }

    fn observe(&self) -> Result<Self::Observation> {
        self.validate()?;
        Ok(SemanticObservation {
            signal: self.state.clone(),
        })
    }

    fn prior(&self) -> Result<Self::Posterior> {
        self.validate()?;
        Ok(self.clone())
    }

    fn update(&mut self, observation: &Self::Observation) -> Result<()> {
        self.validate()?;
        self.state = observation.signal.clone();
        self.confidence = (self.confidence * 1.1).min(1.0);
        Ok(())
    }

    fn entropy(&self) -> Result<f64> {
        self.validate()?;
        Ok(if self.confidence == 0.0 || self.confidence == 1.0 {
            0.0
        } else {
            -self.confidence * self.confidence.ln()
                - (1.0 - self.confidence) * (1.0 - self.confidence).ln()
        })
    }

    fn mean(&self) -> Result<f64> {
        self.validate()?;
        Ok(self.confidence)
    }
}
