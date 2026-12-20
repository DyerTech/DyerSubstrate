from pathlib import Path
import re

root = Path(__file__).resolve().parents[1]
expected = {
    "failsafe": root / "crates/failsafe/src/lib.rs",
    "operations": root / "crates/operations/src/lib.rs",
    "commercial": root / "crates/commercial/src/lib.rs",
    "continuity": root / "crates/continuity/src/lib.rs",
}
checks = {}
for name, path in expected.items():
    checks[f"{name} source exists"] = path.is_file() and path.stat().st_size > 1000
    test_path = root / "crates" / name / "tests"
    checks[f"{name} tests exist"] = path.is_file() and ("#[test]" in path.read_text(encoding="utf-8") or (test_path.is_dir() and any("#[test]" in f.read_text(encoding="utf-8") for f in test_path.glob("*.rs"))))
manifest_text = "\n".join(p.read_text(encoding="utf-8") for p in (root / "crates").glob("*/Cargo.toml"))
checks["no runtime dependency declarations"] = not re.search(r"(?m)^\s*[A-Za-z0-9_-]+\s*=\s*\{?\s*version\s*=", manifest_text)
checks["workspace CI exists"] = (root / ".github/workflows/ci.yml").is_file()
checks["missing phase 2 documented"] = "Phase 2" in (root / "docs/INTEGRATION-STATUS.md").read_text(encoding="utf-8")
checks["proprietary IP notice exists"] = "Matt Dyer / Dyer-Tech" in (root / "docs/IP-PROVENANCE.md").read_text(encoding="utf-8")
for label, passed in checks.items():
    print(("PASS" if passed else "FAIL") + " " + label)
if not all(checks.values()):
    raise SystemExit(1)
print(f"{sum(checks.values())}/{len(checks)} workspace static checks passed")
