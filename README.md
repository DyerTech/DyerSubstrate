# DyerSubstrateOS — Dyer-Tech engineering workspace

**Owner/authorship assertion:** Matt Dyer / Dyer-Tech  
**Candidate line:** 0.8.0 integration candidate  
**Rust edition:** 2021  
**Runtime dependencies:** none declared in the included crates

## Current workspace

| Crate | Scope |
|---|---|
| `dyersubstrateos-core` | Bounded tensor shapes, f32 tensor operations, and validated compute-graph IR |
| `dyersubstrateos-protocol` | Versioned binary frame codec with strict size, length, version, and message-kind validation |
| `dyer-substrateos-failsafe` | Process-local safety state, bulkhead permits, rollback lease contract, bounded telemetry |
| `dyersubstrateos-operations` | Process-local tenant quota reservations and usage metering |
| `dyersubstrateos-commercial` | Feature entitlements, admission evaluation, deterministic quotation |
| `dyersubstrateos-continuity` | Critical-reserve planning, constrained recovery workflow, canonical assurance receipt encoding |

## Build and verify

The checked-in Rust source is authoritative. CI compiles it directly; no archive extraction or source-rewriting step is permitted.

```sh
python scripts/verify_workspace.py
cargo fmt --all -- --check
cargo check --workspace --all-targets
cargo test --workspace --all-targets
cargo test --workspace --all-targets --release
cargo clippy --workspace --all-targets -- -D warnings
```

CI executes these gates on Linux x64, Windows x64, and Windows ARM64.

## Scope and release status

This repository now includes foundational compute and protocol codec libraries alongside the Phase 3, 4, 6, and 7 increments. Phase 5 remains a verification and assurance workstream, not a separate runtime crate.

The protocol crate implements framing and message-kind validation only. It does not implement a listener, peer authentication, encryption, replay defense, request dispatch, or a complete graph serializer. The core crate implements f32 CPU reference tensor primitives and graph validation only. It does not implement the full HAL, accelerator backends, precision controller, sparse kernels, simulator, automatic differentiation, optimizer, tokenizer, or model runtime.

The current workspace is not yet a complete DyerSubstrateOS service. Missing production integrations include durable DyerState transactions, DYID authentication, DyerGov authorization, DyBridge-controlled external boundaries, scheduler/placement/dispatch, authenticated mesh, distributed consensus/fencing, model registry/serving, federated training, service APIs/UI, deployment installers, signed release artifacts, and device-level recovery validation.

## Security boundaries

- No unsafe Rust is permitted in the included crates.
- No custom cryptography is implemented. Authentication and signing must use independently reviewed cryptographic implementations and protected key custody.
- Process-local locks are not distributed consistency.
- In-memory audit/operations records are not durable or tamper-evident evidence.
- A passing CI run is necessary but not sufficient for production release.

## IP and provenance

Copyright (c) 2026 Matt Dyer / Dyer-Tech. All rights reserved. This is an ownership assertion for independently authored Dyer-Tech contributions, not a legal determination of patentability, novelty, non-infringement, or chain of title. See `docs/IP-PROVENANCE.md`.
