# Semantic API notes

Coheron's numerical models have explicit mathematical definitions:

- Gaussian fusion uses inverse-variance precision weighting.
- Kalman prediction uses a constant-velocity model.
- Polynomial updates use the residual between an observation and the predicted polynomial output.
- Dirichlet probabilities are normalized concentration parameters.

The semantic-control API is deliberately less prescriptive. `SemanticState` and `ControlLaw` are
bounded summaries intended to support experimentation. In particular:

- Coherence is derived from a logistic transform of average model entropy.
- Phase is an increasing angle in radians, derived from the engine step count.
- Torque and alignment are application-level scalar signals.

These values do not establish semantic correctness, physical control stability, or convergence.
Applications should treat them as experimental features and define their own safety constraints.

Terms such as resonance and coherence describe this experimental layer. They do not imply quantum,
cognitive, or biological behavior.
