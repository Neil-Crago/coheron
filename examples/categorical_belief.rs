use coheron::{BeliefTensor, CategoryObservation, DirichletBelief};

fn main() -> coheron::Result<()> {
    let mut routing = DirichletBelief::new(vec![1.0, 1.0, 1.0])?;
    routing.update(&CategoryObservation { category: 0 })?;
    routing.update(&CategoryObservation { category: 0 })?;
    routing.update(&CategoryObservation { category: 2 })?;

    println!(
        "route probabilities: {:?}, predictive entropy: {:.3}",
        routing.probabilities()?,
        routing.entropy()?
    );
    Ok(())
}
