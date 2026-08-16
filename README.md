# DynSentinel

[![CI](https://github.com/nailuJ-dev/dynsentinel/actions/workflows/ci.yml/badge.svg)](https://github.com/nailuJ-dev/dynsentinel/actions/workflows/ci.yml)
![Rust](https://img.shields.io/badge/Rust-1.85%2B-orange)
![License](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue)
![Domain](https://img.shields.io/badge/domain-embedded%20anomaly%20detection-2f855a)

**Detect when a physical system stops obeying its own dynamics — not merely when a sensor value looks unusual.**

DynSentinel is a bounded Rust runtime for multivariate anomaly detection in dynamical systems. Instead of looking only at absolute sensor deviation, it scores both **state consistency** and **temporal derivative consistency**, producing an explainable anomaly score with per-channel contributions.

The result is a compact foundation for condition monitoring, predictive maintenance, embedded diagnostics, and safety-oriented telemetry pipelines where interpretability and bounded execution matter as much as detection quality.

> **Design principle:** physics-aware residuals should be explainable, deterministic, and cheap enough to move toward the edge.

## Why this matters

A sensor can be individually plausible while the *relationship between state and time* is physically implausible.

Examples:

- pressure remains within its normal range but changes too quickly;
- battery voltage looks nominal while its derivative is inconsistent with the operating regime;
- a turbine sensor drifts slowly enough to evade static thresholds;
- two channels remain individually valid but their dynamics diverge from the expected profile.

DynSentinel evaluates this second layer of behavior.

## What is implemented

The current engine includes:

- multivariate timestamped sensor windows;
- expected state baselines per channel;
- expected first-derivative baselines per channel;
- independent state and derivative scales;
- configurable state/derivative weighting;
- bounded anomaly thresholding;
- per-channel contribution reporting;
- strict timestamp ordering;
- finite-value checks;
- maximum channel and sample limits;
- deterministic scoring with no hidden model state;
- CLI demo and JSON analysis;
- HTTP analysis service;
- optional bearer API key;
- bounded body size, concurrency, and execution time;
- health, readiness, metrics, request IDs, structured logging, and graceful shutdown;
- hardened OCI and Kubernetes deployment assets;
- CI, dependency policy, security documentation, and reproducibility tooling.

## Detection model

For each channel, DynSentinel compares observed values against two expectations:

```text
state residual      = |x - baseline| / state_scale
derivative residual = |dx/dt - expected_derivative| / derivative_scale
```

The detector then combines both components using explicit weights:

```text
score = state_weight * state_residual
      + derivative_weight * derivative_residual
```

The implementation aggregates the temporal window and exposes channel-level contributions so operators can see *why* a sample window was considered anomalous.

This is deliberately more transparent than a black-box anomaly score.

## Architecture

```text
dynsentinel/
├── crates/
│   ├── dynsentinel-core/       # validation, residuals, scoring, contribution analysis
│   ├── dynsentinel-cli/        # local demo and JSON analysis
│   └── dynsentinel-service/    # bounded Axum API
├── examples/request.json
├── scripts/                    # verification and smoke checks
├── deploy/kubernetes/
├── .github/workflows/
├── Dockerfile
├── docker-compose.yml
├── SECURITY.md
├── THREAT_MODEL.md
└── REPRODUCIBILITY.md
```

The core crate is pure domain logic. Transport, authentication, and deployment are kept outside the detector.

## Quick start

```bash
cargo generate-lockfile
make verify
cargo run -p dynsentinel-cli --
```

Analyze the provided example:

```bash
cargo run -p dynsentinel-cli -- --input examples/request.json
```

The request defines:

```json
{
  "profile": {
    "channel_names": ["pressure_kpa", "temperature_c"],
    "baseline": [100.0, 20.0],
    "state_scale": [2.0, 1.0],
    "expected_derivative": [0.0, 0.0],
    "derivative_scale": [2.0, 1.0]
  },
  "config": {
    "state_weight": 0.4,
    "derivative_weight": 0.6,
    "threshold": 2.5,
    "min_samples": 3
  },
  "samples": [
    {"timestamp_micros": 0, "values": [100.0, 20.0]},
    {"timestamp_micros": 1000000, "values": [100.2, 20.1]},
    {"timestamp_micros": 2000000, "values": [100.1, 20.0]}
  ]
}
```

The response includes the aggregate score, anomaly decision, and contribution of each channel.

## HTTP service

```bash
cargo run -p dynsentinel-service
```

```text
GET  /healthz
GET  /readyz
GET  /metrics
POST /v1/analyze
```

Optional authentication:

```bash
export APP_API_KEY='replace-me'
```

Then send:

```bash
curl -sS http://127.0.0.1:8080/v1/analyze \
  -H 'content-type: application/json' \
  -H 'authorization: Bearer replace-me' \
  --data-binary @examples/request.json
```

## Domain limits

The reference implementation bounds work explicitly:

- up to 256 channels;
- up to 4,096 samples per request;
- channel names up to 64 bytes;
- strictly increasing timestamps;
- finite sensor values and profile parameters;
- explicit minimum sample count.

These limits are part of the safety model, not incidental implementation details.

## Why Rust?

DynSentinel is intended for the space between scientific prototyping and embedded/system deployment. Rust gives the project:

- predictable memory behavior;
- no garbage collector;
- a strict type boundary around telemetry;
- safe concurrency for service deployment;
- portability toward Linux edge devices and embedded targets;
- a path to SIMD or no-std components later without rewriting the domain model.

## Security and reliability

The repository applies:

- `#![forbid(unsafe_code)]` in the domain core;
- workspace lint gates against `unwrap`, `expect`, and panic-prone code paths;
- strict JSON structures with unknown-field rejection;
- finite-value validation;
- bounded computational complexity;
- optional API authentication;
- request timeouts and concurrency gates;
- non-root containers and hardened Kubernetes settings;
- no direct hardware actuation path.

DynSentinel reports diagnostics. It does not autonomously control machinery.

See [`SECURITY.md`](SECURITY.md) and [`THREAT_MODEL.md`](THREAT_MODEL.md).

## Where it can create value

Potential applications include:

- rotating machinery and turbomachinery monitoring;
- battery and power-system diagnostics;
- industrial pumps and compressors;
- robotics and autonomous-platform health monitoring;
- spacecraft subsystem telemetry;
- avionics test benches;
- embedded predictive-maintenance gateways.

The same core can run behind a service today and be progressively reduced toward edge deployment later.

## Productization paths

High-value extensions include:

1. learned latent-state models behind the same report contract;
2. adaptive baselines by operating regime;
3. robust derivative estimators for noisy sampling;
4. quantized fixed-point execution;
5. no-std / embedded profiles;
6. streaming windows rather than request/response batches;
7. sensor provenance and signature verification;
8. concept-drift monitoring;
9. calibration tools for false-positive targets;
10. fleet-level anomaly aggregation and dashboards.

## Project status

DynSentinel is a **production-oriented reference detector and runtime scaffold**. The current algorithm is deliberately lightweight and interpretable. It establishes the validation, scoring, explainability, service, deployment, and security surfaces required before introducing higher-capacity learned models.

It is not a certified safety monitor and should not be used as the sole basis for safety-critical actuation.

## Runtime configuration

| Variable | Default | Bounds / purpose |
|---|---:|---|
| `APP_BIND` | `0.0.0.0:8080` | HTTP bind address |
| `APP_MAX_BODY_BYTES` | `1048576` | `1..=16777216` |
| `APP_MAX_CONCURRENCY` | `32` | `1..=1024` |
| `APP_REQUEST_TIMEOUT_SECONDS` | `30` | `1..=300` |
| `APP_API_KEY` | unset | optional bearer token, `1..=256` bytes |
| `RUST_LOG` | `info` | tracing filter |

## Deployment

```bash
docker compose up --build
kubectl apply -f deploy/kubernetes/deployment.yaml
```

## Verification

```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
RUSTDOCFLAGS='-D warnings' cargo doc --workspace --all-features --no-deps
cargo audit
cargo deny check
```

Or simply:

```bash
make verify
make smoke
```

## License

MIT OR Apache-2.0.
