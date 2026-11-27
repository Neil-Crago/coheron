use crate::error::Result;
use crate::fusion::FusionStrategy;
use crate::structs::{ControlLaw, SemanticState};
use crate::traits::BeliefTensor;

/// Orchestrates a collection of beliefs and exposes summaries after each step.
pub struct SemanticEngine<B, F>
where
    B: BeliefTensor,
    F: FusionStrategy<B>,
{
    beliefs: Vec<B>,
    fusion: F,
    state: SemanticState,
    step: usize,
}

impl<B, F> SemanticEngine<B, F>
where
    B: BeliefTensor,
    B::Posterior: BeliefTensor,
    F: FusionStrategy<B>,
{
    pub fn new(beliefs: Vec<B>, fusion: F) -> Result<Self> {
        for belief in &beliefs {
            belief.validate()?;
        }
        fusion.fuse(&beliefs)?;

        let mut engine = Self {
            beliefs,
            fusion,
            state: SemanticState::default(),
            step: 0,
        };
        engine.recompute_state()?;
        Ok(engine)
    }

    pub fn beliefs(&self) -> &[B] {
        &self.beliefs
    }

    pub fn state(&self) -> &SemanticState {
        &self.state
    }

    pub fn push(&mut self, belief: B) -> Result<()> {
        belief.validate()?;
        self.beliefs.push(belief);
        if let Err(error) = self.recompute_state() {
            self.beliefs.pop();
            let _ = self.recompute_state();
            return Err(error);
        }
        Ok(())
    }

    pub fn step(&mut self) -> Result<B::Posterior> {
        let posterior = self.fusion.fuse(&self.beliefs)?;
        self.step += 1;
        self.recompute_state()?;
        Ok(posterior)
    }

    pub fn step_with_control(&mut self) -> Result<(B::Posterior, ControlLaw)> {
        let posterior = self.step()?;
        let law = self.synthesize_control(&posterior)?;
        Ok((posterior, law))
    }

    pub fn synthesize_control(&self, belief: &B::Posterior) -> Result<ControlLaw> {
        let mean = belief.mean()?;
        let entropy = belief.entropy()?.clamp(-700.0, 700.0);
        let confidence = 1.0 / (1.0 + entropy.exp());
        let torque = (mean - 0.5) * 2.0 * confidence;
        let alignment = self.state.coherence * (1.0 - mean.abs()) * 2.0;

        Ok(ControlLaw {
            torque: torque.clamp(-1.0, 1.0),
            alignment: alignment.clamp(-1.0, 1.0),
        })
    }

    fn recompute_state(&mut self) -> Result<()> {
        for belief in &self.beliefs {
            belief.validate()?;
        }
        let mut total_entropy = 0.0;
        for belief in &self.beliefs {
            total_entropy += belief.entropy()?;
        }
        let average_entropy = total_entropy / self.beliefs.len() as f64;
        let coherence = 1.0 / (1.0 + average_entropy.clamp(-700.0, 700.0).exp());
        let phase = self.step as f64 * 0.55;
        self.state = SemanticState { coherence, phase };
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use crate::beliefs::GaussianBelief;
    use crate::fusion::GaussianFusion;

    use super::SemanticEngine;

    #[test]
    fn engine_fuses_and_tracks_coherence() {
        let beliefs = vec![
            GaussianBelief::new(0.2, 0.5, 0.0).unwrap(),
            GaussianBelief::new(0.8, 0.2, 0.0).unwrap(),
        ];
        let mut engine = SemanticEngine::new(beliefs, GaussianFusion).unwrap();

        let posterior = engine.step().unwrap();
        assert!(posterior.mean.is_finite());
        assert!((0.0..=1.0).contains(&engine.state().coherence));
        assert!(engine.state().phase > 0.0);
    }

    #[test]
    fn empty_engines_are_rejected_by_the_fusion_contract() {
        let result = SemanticEngine::<GaussianBelief, _>::new(vec![], GaussianFusion);
        assert!(result.is_err());
    }

    #[test]
    fn engine_synthesizes_bounded_control_law() {
        let beliefs = vec![
            GaussianBelief::new(0.2, 0.5, 0.0).unwrap(),
            GaussianBelief::new(0.8, 0.2, 0.0).unwrap(),
        ];
        let mut engine = SemanticEngine::new(beliefs, GaussianFusion).unwrap();

        let (_, law) = engine.step_with_control().unwrap();
        assert!((-1.0..=1.0).contains(&law.torque));
        assert!((-1.0..=1.0).contains(&law.alignment));
    }
}
