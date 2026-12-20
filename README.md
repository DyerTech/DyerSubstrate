# DyerSubstrateOS — Integrated Engineering Workspace

**Dyer-Tech proprietary engineering repository**  
Owner/authorship assertion: Matt Dyer / Dyer-Tech  
Integration candidate: 0.7.1-rc.1  
Rust edition: 2021  
Runtime dependencies: none declared

## Scope

This workspace integrates source artifacts actually available for Phases 3, 4, 6, and 7:

| Crate | Increment | Responsibility |
|---|---:|---|
| dyer-substrateos-failsafe | 0.3.1 | Process-local safety state, bulkhead permits, rollback lease coordination, bounded telemetry |
| dyersubstrateos-operations | 0.4.1 | Tenant quota reservation, usage metering, settlement arithmetic |
| dyersubstrateos-commercial | 0.6.1 | Feature entitlements, admission evaluation, deterministic quotes |
| dyersubstrateos-continuity | 0.7.1 | Critical-reserve planning, constrained recovery workflow, canonical assurance receipt encoding |

Phase 2's core protocol/graph package and the original Phase 1 core implementation were not present in the available source artifacts and are intentionally not fabricated. Phase 5 is a verification/reporting increment, not a runtime crate. Canonical crate source is in artifacts/dyersubstrateos-source-0.7.1-rc1.tar.xz; CI restores it and applies the reviewed source correction in patches/failsafe-compile-fix.patch before compilation.

## Build and test

    cargo fmt --all
    cargo test --workspace --all-targets
    cargo clippy --workspace --all-targets

CI runs formatting, tests, and Clippy on Linux and Windows runners. A successful CI run is required before promoting this candidate.

## Security boundaries

- These crates are local/process-level libraries, not a distributed runtime or OS supervisor.
- No crate replaces DYID authentication, DyerGov authorization, DyerState durability, or DyBridge controls.
- No crate performs cryptographic signing. Canonical bytes are serialization inputs, not signatures or proof of truth.
- No crate claims durable rollback, process checkpointing, cross-node consensus, or production SLA enforcement.
- Capacity decisions require a durable atomic scheduler/reservation authority to prevent stale-snapshot over-admission.
- The operations ledger is process-local and volatile until integrated with a reviewed DyerState adapter.

This is an integration candidate, not a production release. Compiler, unit-test, Clippy, ARM64 Windows, concurrency stress, fuzz, fault-injection, security review, and deployment results must be recorded as actual evidence.

## IP notice

Copyright (c) 2026 Matt Dyer / Dyer-Tech. All rights reserved. This notice records a rights assertion; it does not independently establish patentability, novelty, freedom to operate, or legal chain of title. See docs/IP-PROVENANCE.md.
