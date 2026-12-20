# DyerSubstrateOS — Dyer-Tech engineering workspace

**Owner/authorship assertion:** Matt Dyer / Dyer-Tech  
**Candidate line:** 0.8.0 integration candidate  
**Rust edition:** 2021  
**Runtime dependencies:** none declared in the six included crates

## Current workspace

| Crate | Scope |
|---|---|
| `dyersubstrateos-core` | Bounded tensor shapes, f32 tensor construction/add/ReLU/matmul, validated compute-graph IR with deterministic f32 CPU execution for Add/MatMul/ReLU |
| `dyersubstrateos-protocol` | Versioned binary frame codec with strict size, length, version, and message-kind validation |
| `dyer-substrateos-failsafe` | Process-local safety state, bulkhead permits, rollback lease/verifier contract, bounded telemetry |
| `dyersubstrateos-operations` | Process-local tenant quota reservations and usage metering |
| `dyersubstrateos-commercial` | Feature entitlements, admission evaluation, deterministic quotation |
| `dyersubstrateos-continuity` | Critical-reserve planning, constrained recovery workflow, canonical assurance receipt encoding |

The Phase 1 and Phase 2 crates are tracked directly in the repository. The four earlier Phase 3/4/6/7 crate sources remain in a SHA-256-verified source archive until their individual source files are fully materialized into Git. CI extracts that archive into an isolated build directory, adds the tracked Phase 1/2 crates, and compiles the resulting six-crate workspace. It never overwrites tracked source files.

## Build and verify

```sh
python scripts/prepare_ci_workspace.py
python scripts/verify_workspace.py target/ci-workspace
cargo fmt --manifest-path target/ci-workspace/Cargo.toml --all -- --check
cargo check --manifest-path target/ci-workspace/Cargo.toml --workspace --all-targets
cargo test --manifest-path target/ci-workspace/Cargo.toml --workspace --all-targets
cargo test --manifest-path target/ci-workspace/Cargo.toml --workspace --all-targets --release
cargo clippy --manifest-path target/ci-workspace/Cargo.toml --workspace --all-targets -- -D warnings
```

CI runs on Linux x64, Windows x64, and Windows ARM64.

## Explicit non-claims

The protocol crate implements framing and message-kind validation only. It does not implement a listener, peer authentication, encryption, replay defense, request dispatch, or complete graph serialization. The core crate implements f32 CPU reference tensor primitives and Add/MatMul/ReLU graph execution. It does not implement the full HAL, accelerator backends, precision controller, sparse kernels, simulator, automatic differentiation, optimizer, tokenizer, or model runtime.

The six crates are not yet a complete DyerSubstrateOS service. Missing production integrations include durable DyerState transactions, DYID authentication, DyerGov authorization, DyBridge-controlled external boundaries, scheduler/placement/dispatch, authenticated mesh, distributed consensus/fencing, model registry/serving, federated training, service APIs/UI, deployment installers, signed release artifacts, and device-level recovery validation.

## Security boundaries

- No custom cryptography is implemented.
- Process-local locks are not distributed consistency.
- In-memory audit/operations records are not durable or tamper-evident evidence.
- A passing CI run is necessary but not sufficient for production release.

## IP and provenance

Copyright (c) 2026 Matt Dyer / Dyer-Tech. All rights reserved. This is an ownership assertion for independently authored Dyer-Tech contributions, not a legal determination of patentability, novelty, non-infringement, or chain of title. See `docs/IP-PROVENANCE.md`.
