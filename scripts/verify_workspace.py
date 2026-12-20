from pathlib import Path
import re
import sys
import tomllib

ROOT = Path(__file__).resolve().parents[1]
WORKSPACE = Path(sys.argv[1]).resolve() if len(sys.argv) > 1 else ROOT / "target" / "ci-workspace"
EXPECTED = ("core", "protocol", "failsafe", "operations", "commercial", "continuity")
failures = []

def require(condition, message):
    if not condition:
        failures.append(message)
        print("FAIL " + message)
    else:
        print("PASS " + message)

workspace_path = WORKSPACE / "Cargo.toml"
if not workspace_path.is_file():
    raise SystemExit(f"prepared workspace manifest missing: {workspace_path}")
workspace = tomllib.loads(workspace_path.read_text(encoding="utf-8"))
members = set(workspace["workspace"]["members"])
require(members == {f"crates/{name}" for name in EXPECTED}, "workspace members exactly match reviewed crate set")

for name in EXPECTED:
    crate = WORKSPACE / "crates" / name
    manifest_path = crate / "Cargo.toml"
    source_path = crate / "src" / "lib.rs"
    require(manifest_path.is_file(), f"{name}: manifest exists")
    require(source_path.is_file() and source_path.stat().st_size > 500, f"{name}: source exists and is non-trivial")
    if not manifest_path.is_file() or not source_path.is_file():
        continue
    manifest = tomllib.loads(manifest_path.read_text(encoding="utf-8"))
    require(not manifest.get("dependencies"), f"{name}: no runtime dependencies")
    require(not manifest.get("dev-dependencies"), f"{name}: no development dependencies")
    source = source_path.read_text(encoding="utf-8")
    require("todo!(" not in source and "unimplemented!(" not in source, f"{name}: no executable stubs")
    require("#[test]" in source or any("#[test]" in p.read_text(encoding="utf-8") for p in (crate / "tests").glob("*.rs")), f"{name}: executable tests present")
    require(not re.search(r"(?m)^\s*unsafe\s*\{", source), f"{name}: no unsafe blocks")

require((ROOT / ".github" / "workflows" / "ci.yml").is_file(), "cross-platform CI workflow exists")
require((ROOT / "crates" / "core" / "src" / "lib.rs").is_file(), "Phase 1 core source is tracked")
require((ROOT / "crates" / "protocol" / "src" / "lib.rs").is_file(), "Phase 2 protocol source is tracked")
require("Matt Dyer / Dyer-Tech" in (ROOT / "NOTICE.txt").read_text(encoding="utf-8"), "Dyer-Tech rights notice is present")

if failures:
    raise SystemExit(f"{len(failures)} workspace verification failure(s)")
print("All prepared workspace verification checks passed.")
