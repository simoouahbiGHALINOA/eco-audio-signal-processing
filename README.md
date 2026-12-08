# eco-audio-signal-processing

A small Rust library for RMS, peak, and clipping analysis of audio samples.

## What this project does

A dependency-free Rust starter that computes basic metrics over normalized mono samples. It does not decode audio files, apply effects, or stream audio.

## What you will find

- A small, typed domain library implementing the core behavior.
- A runnable command-line example with no external service dependency.
- Focused tests for the supported behavior and important invalid inputs.
- CI checks and short design/development notes.

## Requirements

- Rust stable with edition 2024 support (Rust 1.85 or newer).

## Run the example

```powershell
cargo run
```

## Validate changes

```powershell
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test --all-targets
cargo build --all-targets
```

## Boundaries

This repository is a working starter, not a production-ready platform. The README and [architecture notes](docs/architecture.md) describe what is intentionally out of scope. No license is granted by this repository unless one is added separately.

## Documentation

- [Architecture](docs/architecture.md)
- [Development](docs/development.md)
