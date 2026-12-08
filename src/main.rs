use eco_audio_signal_processing::analyze;

fn main() {
    let samples = [0.0, 0.25, -0.5, 0.75];
    match analyze(&samples) {
        Ok(metrics) => println!(
            "rms={:.3} peak={:.3} clipped={}",
            metrics.rms, metrics.peak, metrics.clipped_samples
        ),
        Err(error) => {
            eprintln!("analysis failed: {error:?}");
            std::process::exit(1);
        }
    }
}
