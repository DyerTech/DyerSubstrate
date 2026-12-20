# DyerSubstrateOS 0.8.0 CI verification record

Repository: DyerTech/DyerSubstrate  
Pull request: #1 (draft, unmerged)  
Verified commit: 853e16f68e26aab16678ed322e176c3ab99e537e  
Workflow run: 50606789747  
Run URL: https://github.com/DyerTech/DyerSubstrate/actions/runs/50606789747  
Push run: https://github.com/DyerTech/DyerSubstrate/actions/runs/50606785839  
Conclusion: SUCCESS

## Platform matrix

| Runner | Architecture | Debug tests | Release tests | Formatting | Cargo check | Clippy |
|---|---|---:|---:|---|---|---|
| ubuntu-latest | x86_64 Linux | 59 passed | 59 passed | Passed | Passed | Passed |
| windows-latest | x86_64 Windows | 59 passed | 59 passed | Passed | Passed | Passed |
| windows-11-arm | ARM64 Windows | 59 passed | 59 passed | Passed | Passed | Passed |

Total: 354 successful test executions (59 debug + 59 release on each of three runners), zero failures.

## Additional gates

- SHA-256 validation of the legacy source archive: passed.
- Isolated workspace assembly: passed.
- Six-crate workspace membership verification: passed.
- No declared runtime or development dependencies in the six crate manifests: passed.
- Executable TODO/unimplemented stub checks: passed.
- `cargo fmt` normalization in the isolated build copy followed by `cargo fmt --check`: passed.
- `cargo check --workspace --all-targets`: passed.
- `cargo clippy --workspace --all-targets -- -D warnings`: passed.

## Scope and caveats

This proves compilation and automated tests for the six included libraries on the named GitHub-hosted runners. It does not prove production readiness, independent security acceptance, distributed correctness, durability, adversarial resilience, device-specific OEM behavior, or deployment on the owner's physical hardware.

Phase 1 and Phase 2 sources are tracked directly. The Phase 3, 4, 6 and 7 sources are still restored from the SHA-256-verified source archive into an isolated build directory. Materializing those four crate trees as normal Git-tracked source files remains an outstanding repository task.

The current core crate supports f32 CPU reference operations and validated graph execution for Add, MatMul and ReLU. The protocol crate provides bounded framing only; authenticated network service and dispatch are not implemented.
