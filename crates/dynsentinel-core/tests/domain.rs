#![allow(clippy::expect_used, clippy::unwrap_used)]

use dynsentinel_core::{DynSentinelError, SensorSample, analyze_request, demo_request};

#[test]
fn stable_dynamics_are_not_anomalous() {
    let report = analyze_request(&demo_request()).unwrap();
    assert!(!report.anomalous);
    assert_eq!(report.sample_count, 4);
}

#[test]
fn derivative_jump_is_detected_and_explained() {
    let mut request = demo_request();
    request.samples[3].values[1] = 35.0;
    let report = analyze_request(&request).unwrap();
    assert!(report.anomalous);
    assert_eq!(report.contributions[0].channel, "temperature_c");
}

#[test]
fn non_monotonic_timestamps_are_rejected() {
    let mut request = demo_request();
    request.samples[2].timestamp_micros = request.samples[1].timestamp_micros;
    assert_eq!(analyze_request(&request), Err(DynSentinelError::NonMonotonicTimestamps));
}

#[test]
fn non_finite_samples_are_rejected() {
    let mut request = demo_request();
    request.samples.push(SensorSample {
        timestamp_micros: 4_000_000,
        values: vec![f64::NAN, 20.0],
    });
    assert_eq!(analyze_request(&request), Err(DynSentinelError::InvalidSampleShape));
}

#[test]
fn bundled_example_is_executable() {
    let request: dynsentinel_core::AnalysisRequest = serde_json::from_str(include_str!(
        "../../../examples/request.json"
    ))
    .unwrap();
    assert!(dynsentinel_core::analyze_request(&request).is_ok());
}
