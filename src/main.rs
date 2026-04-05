use clap::Parser;
use laundry_detector::{
    detector::{DetectionResult, Detector},
    file::WavFileSource,
    load_reference,
    mic::MicSource,
};
use std::process::Command;
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc,
};

#[derive(Parser)]
#[command(about = "Detect LG washing machine chime from microphone or audio file")]
struct Args {
    /// Reference chime WAV file
    #[arg(short, long, default_value = "reference_melody.wav")]
    reference: String,

    /// Input WAV file to test instead of microphone
    #[arg(short, long)]
    input: Option<String>,

    /// Detection threshold (0.0–1.0)
    #[arg(short, long, default_value_t = 0.6)]
    threshold: f32,

    /// Cooldown in seconds after a detection before listening again
    #[arg(short, long, default_value_t = 30)]
    cooldown: u64,

    /// Shell command to run on detection (e.g. "notify-send 'Laundry done'")
    #[arg(short = 'd', long)]
    on_detect: Option<String>,

    /// Exit after the first detection
    #[arg(long)]
    once: bool,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();

    let reference = load_reference(&args.reference)?;
    let detector = Detector::new(reference, args.threshold);

    let on_detect_cmd = args.on_detect.clone();
    let on_detected = move |score: f32| {
        println!("Chime detected! (score: {score:.3})");
        if let Some(cmd) = &on_detect_cmd {
            if let Err(e) = Command::new("sh").arg("-c").arg(cmd).spawn() {
                eprintln!("on-detect command failed: {e}");
            }
        }
    };

    if let Some(path) = args.input {
        // File mode: run once and report
        let mut source = WavFileSource::open(&path)?;
        match detector.run(&mut source) {
            DetectionResult::Detected { score } => on_detected(score),
            DetectionResult::NotDetected => println!("No chime detected."),
        }
    } else {
        // Mic mode: run continuously until Ctrl+C
        let running = Arc::new(AtomicBool::new(true));
        ctrlc::set_handler({
            let running = running.clone();
            move || {
                println!("\nStopping...");
                running.store(false, Ordering::SeqCst);
            }
        })?;

        println!("Listening on microphone (Ctrl+C to stop)...");
        let mut source = MicSource::open(running)?;
        detector.run_continuous(&mut source, args.cooldown, &on_detected, args.once);
        println!("Stopped.");
    }

    Ok(())
}
