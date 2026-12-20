from pathlib import Path
import tomllib

ROOT = Path(__file__).resolve().parents[1]
EXPECTED = ("core", "protocol", "failsafe", "operations", "commercial", "continuity")
failures = []

def require(condition, message):
    if not condition:
        failures.append(message)
        print("FAIL " + message)
    else:
        print("PASS " + message)

workspace = tomllib.loads((ROOT / "Cargo.toml").read_text(encoding="utf-8"))
members = set(workspace["workspace"]["members"])
require(members == {f"crates/{name}" for name in EXPECTED}, "workspace members exactly match the reviewed crate set")

for name in EXPECTED:
    crate = ROOT / "crates" / name
    manifest_path = crate / "Cargo.toml"
    source_path = crate / "src" / "lib.rs"
    require(manifest_path.is_file(), f"{name}: manifest exists")
    require(source_path.is_file() and source_path.stat().st_size > 500, f"{name}: source exists and is non-trivial")
    if manifest_path.is_file():
        manifest = tomllib.loads(manifest_path.read_text(encoding="utf-8"))
        require(not manifest.get("dependencies"), f"{name}: no runtime dependencies")
        require(not manifest.get("dev-dependencies"), f"{name}: no development dependencies")
    if source_path.is_file():
        source = source_path.read_text(encoding="utf-8")
        require("#![forbid(unsafe_code)]" in source, f"{name}: unsafe Rust forbidden")
        require("todo!(" not in source and "unimplemented!(" not in source, f"{name}: no executable stubs")
        require("#[test]" in source or any("#[test]" in p.read_text(encoding="utf-8") for p in (crate / "tests").glob("*.rs")), f"{name}: executable tests present")

require((ROOT / ".github" / "workflows" / "ci.yml").is_file(), "cross-platform CI workflow exists")
require(not (ROOT / "scripts" / "restore_workspace.py").exists(), "CI does not restore or overwrite source from an archive")
require(not (ROOT / "scripts" / "apply_source_fixes.py").exists(), "CI does not patch source before compilation")
require("Matt Dyer / Dyer-Tech" in (ROOT / "NOTICE.txt").read_text(encoding="utf-8"), "Dyer-Tech rights notice is present")

if failures:
    raise SystemExit(f"{len(failures)} workspace verification failure(s)")
print("All workspace structure checks passed.")
