use coheron::{BeliefTensor, GaussianBelief, GaussianFusion, Observation};

fn main() -> coheron::Result<()> {
    let mut temperature = GaussianBelief::new(20.0, 2.0_f64.powi(2), 0.0)?;
    temperature.update(&Observation {
        signal: 21.5,
        noise: 1.0,
    })?;

    let sensor_beliefs = [
        temperature,
        GaussianBelief::new(21.0, 0.25, 0.0)?,
        GaussianBelief::new(19.5, 1.0, 0.0)?,
    ];
    let fused = GaussianFusion::fuse(&sensor_beliefs)?;

    println!(
        "fused temperature: mean={:.3}, variance={:.3}",
        fused.mean, fused.variance
    );
    Ok(())
}
