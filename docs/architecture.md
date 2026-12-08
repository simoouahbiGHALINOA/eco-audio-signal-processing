# Architecture

## Scope

A dependency-free Rust starter that computes basic metrics over normalized mono samples. It does not decode audio files, apply effects, or stream audio.

## Design

The starter keeps its domain logic in a small library package and exposes a deterministic command-line example. Inputs and validation are explicit; no external services or credentials are required.

## Production considerations

Before adapting this prototype for production, define persistence, authentication, observability, operational limits, threat model, and integration tests for the target environment.
