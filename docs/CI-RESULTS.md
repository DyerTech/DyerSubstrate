# DyerSubstrateOS GitHub CI verification record

Repository: DyerTech/DyerSubstrate  
Pull request: #1 — integration/0.7.1-rc.1  
Verified commit: 170d9f11312a7d11faf85dbaf1182f7b74d78ba4  
GitHub Actions run: 50600819513  
Run URL: https://github.com/DyerTech/DyerSubstrate/actions/runs/50600819513  
Run conclusion: SUCCESS

## Runner results

| Runner | Architecture | Format | Tests | Clippy | Static checks |
|---|---|---|---:|---|---|
| ubuntu-latest | x86_64 | Passed | 36 passed / 0 failed | Passed | Passed |
| windows-latest | x86_64 | Passed | 36 passed / 0 failed | Passed | Passed |
| windows-11-arm | ARM64 | Passed | 36 passed / 0 failed | Passed | Passed |

Total: 108 successful test executions across the three runner environments.

## Test distribution per runner

- Fail-safe library unit tests: 1
- Fail-safe integration tests: 8
- Operations and metering tests: 9
- Commercial and admission tests: 10
- Continuity and assurance tests: 8

## Corrections discovered by CI

The first CI run exposed a missing Debug implementation for BulkheadState and deprecated atomic fetch_update calls. Those were corrected using an idempotent checked compare-exchange helper and an overflow regression test. A subsequent Windows run exposed an overlay application mismatch; the brittle patch overlay was replaced with a deterministic, checked Python source-correction script. The final run above passed all three environments.

## Scope of this evidence

This verifies the four included Rust libraries and their tests on GitHub-hosted Linux x64, Windows x64, and Windows ARM64 runners. It does not prove production readiness, runtime reliability under adversarial load, device-specific OEM behavior, secure boot integration, crash recovery, distributed consensus, persistence, authorization, cryptographic signing, or deployment on the owner's Galaxy Book. The native ARM64 runner is architecture coverage, not the owner's physical device.
