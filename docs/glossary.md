# Glossary

## Belief

A parameterized representation of uncertainty, such as a Gaussian or Dirichlet distribution.

## Observation

New model input combined with a belief by `update`.

## Posterior

The belief produced after an update or fusion operation.

## Fusion

Combining compatible beliefs into one posterior. Gaussian fusion uses inverse-variance weighting.

## Entropy

A scalar uncertainty summary. Coheron currently exposes differential entropy for Gaussian models
and Shannon entropy for categorical distributions.

## Coherence

An experimental bounded signal derived from average entropy. It is not a statistical guarantee.

## Semantic engine

An orchestrator that owns compatible beliefs, applies a fusion strategy, and reports experimental
coherence, phase, and control summaries.
