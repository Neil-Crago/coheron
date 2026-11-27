use coheron::{BeliefTensor, KalmanBelief, KalmanObservation};

fn main() -> coheron::Result<()> {
    let mut tracker = KalmanBelief {
        state: [0.0, 1.0],
        covariance: [[4.0, 0.0], [0.0, 1.0]],
        process_noise: 0.1,
        measurement_noise: 0.5,
    };

    for (step, measurement) in [1.1, 2.2, 2.9, 4.1].into_iter().enumerate() {
        tracker.predict(1.0)?;
        tracker.update(&KalmanObservation { measurement })?;
        println!(
            "step {step}: position={:.3}, velocity={:.3}",
            tracker.state[0], tracker.state[1]
        );
    }

    Ok(())
}
