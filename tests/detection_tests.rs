use laundry_detector::{
    detector::{DetectionResult, Detector},
    file::WavFileSource,
    load_reference,
};

const THRESHOLD: f32 = 0.6;

fn project_path(relative: &str) -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(relative)
}

fn open_wav(relative: &str) -> WavFileSource {
    let path = project_path(relative);
    WavFileSource::open(&path.to_string_lossy()).expect("failed to open wav")
}

fn make_detector() -> Detector {
    let reference = load_reference(project_path("reference_melody.wav"))
        .expect("failed to load reference");
    Detector::new(reference, THRESHOLD)
}

// --- should detect ---

#[test]
fn test_exact_match() {
    let detector = make_detector();
    let mut source = open_wav("tests/test_exact.wav");
    let result = detector.run(&mut source);
    assert!(
        matches!(result, DetectionResult::Detected { .. }),
        "exact copy of reference must be detected"
    );
}

#[test]
fn test_chime_in_noise() {
    let detector = make_detector();
    let mut source = open_wav("tests/test_chime_in_noise.wav");
    let result = detector.run(&mut source);
    assert!(
        matches!(result, DetectionResult::Detected { .. }),
        "chime mixed with noise must be detected"
    );
}

#[test]
fn test_chime_padded() {
    let detector = make_detector();
    let mut source = open_wav("tests/test_chime_padded.wav");
    let result = detector.run(&mut source);
    assert!(
        matches!(result, DetectionResult::Detected { .. }),
        "chime preceded and followed by silence must be detected"
    );
}

// --- should not detect ---

#[test]
fn test_silence_no_match() {
    let detector = make_detector();
    let mut source = open_wav("tests/test_silence.wav");
    let result = detector.run(&mut source);
    assert_eq!(result, DetectionResult::NotDetected, "silence must not trigger detection");
}

#[test]
fn test_noise_no_match() {
    let detector = make_detector();
    let mut source = open_wav("tests/test_noise.wav");
    let result = detector.run(&mut source);
    assert_eq!(result, DetectionResult::NotDetected, "white noise must not trigger detection");
}

// --- score quality ---

#[test]
fn test_exact_match_score() {
    let detector = make_detector();
    let mut source = open_wav("tests/test_exact.wav");
    let result = detector.run(&mut source);
    if let DetectionResult::Detected { score } = result {
        assert!(score >= 0.9, "exact match score must be >= 0.9, got {score}");
    } else {
        panic!("exact match must be detected");
    }
}

#[test]
fn test_chime_in_noise_score_lower_than_exact() {
    let detector = make_detector();

    let mut exact_source = open_wav("tests/test_exact.wav");
    let mut noisy_source = open_wav("tests/test_chime_in_noise.wav");

    let exact_score = match detector.run(&mut exact_source) {
        DetectionResult::Detected { score } => score,
        _ => panic!("exact match must be detected"),
    };
    let noisy_score = match detector.run(&mut noisy_source) {
        DetectionResult::Detected { score } => score,
        _ => panic!("chime in noise must be detected"),
    };

    assert!(
        exact_score > noisy_score,
        "exact match score ({exact_score}) must exceed noisy score ({noisy_score})"
    );
}
