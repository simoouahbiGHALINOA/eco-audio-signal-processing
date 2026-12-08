#[derive(Debug, PartialEq)]
pub struct Metrics {
    pub rms: f32,
    pub peak: f32,
    pub clipped_samples: usize,
}

#[derive(Debug, PartialEq)]
pub enum AnalysisError {
    EmptyInput,
    NonFiniteSample,
}

pub fn analyze(samples: &[f32]) -> Result<Metrics, AnalysisError> {
    if samples.is_empty() {
        return Err(AnalysisError::EmptyInput);
    }
    if samples.iter().any(|sample| !sample.is_finite()) {
        return Err(AnalysisError::NonFiniteSample);
    }

    let peak = samples
        .iter()
        .map(|sample| sample.abs())
        .fold(0.0, f32::max);
    let mean_square =
        samples.iter().map(|sample| sample * sample).sum::<f32>() / samples.len() as f32;
    let clipped_samples = samples.iter().filter(|sample| sample.abs() >= 1.0).count();

    Ok(Metrics {
        rms: mean_square.sqrt(),
        peak,
        clipped_samples,
    })
}

#[cfg(test)]
mod tests {
    use super::{AnalysisError, Metrics, analyze};

    #[test]
    fn computes_signal_metrics() {
        let metrics = analyze(&[0.0, 0.5, -1.0]).expect("finite samples");
        assert_eq!(
            metrics,
            Metrics {
                rms: (1.25_f32 / 3.0).sqrt(),
                peak: 1.0,
                clipped_samples: 1,
            }
        );
    }

    #[test]
    fn rejects_empty_or_non_finite_input() {
        assert_eq!(analyze(&[]), Err(AnalysisError::EmptyInput));
        assert_eq!(analyze(&[f32::NAN]), Err(AnalysisError::NonFiniteSample));
    }
}
