use crate::error::Result;

/// Common operations supported by uncertainty representations.
///
/// Implementations must reject invalid internal state from [`validate`](Self::validate).
/// `mean` and `entropy` are scalar summaries; callers that need richer summaries should use
/// model-specific accessors instead.
pub trait BeliefTensor {
    type State;
    type Observation;
    type Posterior;

    fn validate(&self) -> Result<()>;
    fn observe(&self) -> Result<Self::Observation>;
    fn prior(&self) -> Result<Self::Posterior>;
    fn update(&mut self, observation: &Self::Observation) -> Result<()>;
    fn entropy(&self) -> Result<f64>;
    fn mean(&self) -> Result<f64>;
}

pub trait GradientToObservation<G, O> {
    fn convert(gradient: &G) -> O;
}
