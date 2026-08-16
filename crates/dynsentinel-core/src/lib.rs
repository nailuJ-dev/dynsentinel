//! Physics-inspired anomaly detection for bounded multivariate sensor windows.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};
use thiserror::Error;

const MAX_CHANNELS: usize = 256;
const MAX_SAMPLES: usize = 4_096;
const MAX_CHANNEL_NAME_BYTES: usize = 64;

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct SensorSample {
    pub timestamp_micros: u64,
    pub values: Vec<f64>,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct DynamicsProfile {
    pub channel_names: Vec<String>,
    pub baseline: Vec<f64>,
    pub state_scale: Vec<f64>,
    pub expected_derivative: Vec<f64>,
    pub derivative_scale: Vec<f64>,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct DetectorConfig {
    pub state_weight: f64,
    pub derivative_weight: f64,
    pub threshold: f64,
    pub min_samples: usize,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct AnalysisRequest {
    pub profile: DynamicsProfile,
    pub config: DetectorConfig,
    pub samples: Vec<SensorSample>,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct ChannelContribution {
    pub channel: String,
    pub state_rms: f64,
    pub derivative_rms: f64,
    pub score: f64,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct DetectionReport {
    pub score: f64,
    pub anomalous: bool,
    pub sample_count: usize,
    pub contributions: Vec<ChannelContribution>,
}

#[derive(Debug, Error, PartialEq)]
pub enum DynSentinelError {
    #[error("profile vectors must contain the same number of channels in 1..={MAX_CHANNELS}")]
    InvalidProfileShape,
    #[error("channel names must be unique and contain 1..={MAX_CHANNEL_NAME_BYTES} bytes")]
    InvalidChannelNames,
    #[error("profile and configuration values must be finite and scales must be positive")]
    InvalidNumericConfiguration,
    #[error("sample window must contain the configured minimum and at most {MAX_SAMPLES} samples")]
    InvalidWindowLength,
    #[error("each sample must contain exactly one finite value per channel")]
    InvalidSampleShape,
    #[error("sample timestamps must be strictly increasing")]
    NonMonotonicTimestamps,
    #[error("derived anomaly score is non-finite")]
    NumericalFailure,
}

pub fn analyze_request(request: &AnalysisRequest) -> Result<DetectionReport, DynSentinelError> {
    validate_profile(&request.profile)?;
    validate_config(&request.config)?;
    validate_samples(&request.samples, request.profile.channel_names.len(), request.config.min_samples)?;

    let channel_count = request.profile.channel_names.len();
    let sample_count = request.samples.len();
    let derivative_count = sample_count - 1;
    let mut contributions = Vec::with_capacity(channel_count);

    for channel_index in 0..channel_count {
        let state_sum = request
            .samples
            .iter()
            .map(|sample| {
                let residual = (sample.values[channel_index] - request.profile.baseline[channel_index])
                    / request.profile.state_scale[channel_index];
                residual * residual
            })
            .sum::<f64>();
        let state_rms = (state_sum / sample_count as f64).sqrt();

        let mut derivative_sum = 0.0_f64;
        for pair in request.samples.windows(2) {
            let delta_micros = pair[1]
                .timestamp_micros
                .checked_sub(pair[0].timestamp_micros)
                .ok_or(DynSentinelError::NonMonotonicTimestamps)?;
            if delta_micros == 0 {
                return Err(DynSentinelError::NonMonotonicTimestamps);
            }
            let delta_seconds = delta_micros as f64 / 1_000_000.0;
            let derivative =
                (pair[1].values[channel_index] - pair[0].values[channel_index]) / delta_seconds;
            let residual = (derivative - request.profile.expected_derivative[channel_index])
                / request.profile.derivative_scale[channel_index];
            derivative_sum += residual * residual;
        }
        let derivative_rms = (derivative_sum / derivative_count as f64).sqrt();
        let score = request.config.state_weight * state_rms
            + request.config.derivative_weight * derivative_rms;
        if !state_rms.is_finite() || !derivative_rms.is_finite() || !score.is_finite() {
            return Err(DynSentinelError::NumericalFailure);
        }
        contributions.push(ChannelContribution {
            channel: request.profile.channel_names[channel_index].clone(),
            state_rms,
            derivative_rms,
            score,
        });
    }

    let aggregate = contributions.iter().map(|item| item.score * item.score).sum::<f64>();
    let score = (aggregate / channel_count as f64).sqrt();
    if !score.is_finite() {
        return Err(DynSentinelError::NumericalFailure);
    }
    contributions.sort_by(|left, right| {
        right
            .score
            .total_cmp(&left.score)
            .then_with(|| left.channel.cmp(&right.channel))
    });

    Ok(DetectionReport {
        score,
        anomalous: score >= request.config.threshold,
        sample_count,
        contributions,
    })
}

#[must_use]
pub fn demo_request() -> AnalysisRequest {
    AnalysisRequest {
        profile: DynamicsProfile {
            channel_names: vec!["pressure_kpa".to_owned(), "temperature_c".to_owned()],
            baseline: vec![100.0, 20.0],
            state_scale: vec![2.0, 1.0],
            expected_derivative: vec![0.0, 0.0],
            derivative_scale: vec![2.0, 1.0],
        },
        config: DetectorConfig {
            state_weight: 0.4,
            derivative_weight: 0.6,
            threshold: 2.5,
            min_samples: 3,
        },
        samples: vec![
            SensorSample { timestamp_micros: 0, values: vec![100.0, 20.0] },
            SensorSample { timestamp_micros: 1_000_000, values: vec![100.2, 20.1] },
            SensorSample { timestamp_micros: 2_000_000, values: vec![100.1, 20.0] },
            SensorSample { timestamp_micros: 3_000_000, values: vec![100.2, 20.1] },
        ],
    }
}

fn validate_profile(profile: &DynamicsProfile) -> Result<(), DynSentinelError> {
    let channels = profile.channel_names.len();
    if !(1..=MAX_CHANNELS).contains(&channels)
        || profile.baseline.len() != channels
        || profile.state_scale.len() != channels
        || profile.expected_derivative.len() != channels
        || profile.derivative_scale.len() != channels
    {
        return Err(DynSentinelError::InvalidProfileShape);
    }
    let mut names = BTreeSet::new();
    for name in &profile.channel_names {
        if name.is_empty() || name.len() > MAX_CHANNEL_NAME_BYTES || !names.insert(name) {
            return Err(DynSentinelError::InvalidChannelNames);
        }
    }
    let values_finite = profile
        .baseline
        .iter()
        .chain(profile.expected_derivative.iter())
        .all(|value| value.is_finite());
    let state_scales_valid = profile.state_scale.iter().all(|value| value.is_finite() && *value > 0.0);
    let derivative_scales_valid = profile
        .derivative_scale
        .iter()
        .all(|value| value.is_finite() && *value > 0.0);
    if !values_finite || !state_scales_valid || !derivative_scales_valid {
        return Err(DynSentinelError::InvalidNumericConfiguration);
    }
    Ok(())
}

fn validate_config(config: &DetectorConfig) -> Result<(), DynSentinelError> {
    let weights_valid = config.state_weight.is_finite()
        && config.derivative_weight.is_finite()
        && config.state_weight >= 0.0
        && config.derivative_weight >= 0.0
        && config.state_weight + config.derivative_weight > 0.0;
    if !weights_valid
        || !config.threshold.is_finite()
        || config.threshold <= 0.0
        || !(2..=MAX_SAMPLES).contains(&config.min_samples)
    {
        return Err(DynSentinelError::InvalidNumericConfiguration);
    }
    Ok(())
}

fn validate_samples(
    samples: &[SensorSample],
    channels: usize,
    minimum: usize,
) -> Result<(), DynSentinelError> {
    if samples.len() < minimum || samples.len() > MAX_SAMPLES {
        return Err(DynSentinelError::InvalidWindowLength);
    }
    let mut previous = None;
    for sample in samples {
        if sample.values.len() != channels || !sample.values.iter().all(|value| value.is_finite()) {
            return Err(DynSentinelError::InvalidSampleShape);
        }
        if previous.is_some_and(|timestamp| sample.timestamp_micros <= timestamp) {
            return Err(DynSentinelError::NonMonotonicTimestamps);
        }
        previous = Some(sample.timestamp_micros);
    }
    Ok(())
}
