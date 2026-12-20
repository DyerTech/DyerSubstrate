from pathlib import Path, PurePosixPath
import hashlib
import shutil
import tarfile

ROOT = Path(__file__).resolve().parents[1]
BUILD = ROOT / "target" / "ci-workspace"
ARCHIVE = ROOT / "artifacts" / "dyersubstrateos-source-0.7.1-rc1.tar.xz"
CHECKSUM = ROOT / "artifacts" / "dyersubstrateos-source-0.7.1-rc1.tar.xz.sha256"

if not ARCHIVE.is_file() or not CHECKSUM.is_file():
    raise SystemExit("verified source archive or checksum sidecar is missing")
parts = CHECKSUM.read_text(encoding="utf-8").strip().split()
if len(parts) != 2 or Path(parts[1]).name != ARCHIVE.name:
    raise SystemExit("invalid source archive checksum sidecar")
digest = hashlib.sha256(ARCHIVE.read_bytes()).hexdigest()
if digest.lower() != parts[0].lower():
    raise SystemExit("source archive SHA-256 mismatch")

if BUILD.exists():
    shutil.rmtree(BUILD)
BUILD.mkdir(parents=True)
with tarfile.open(ARCHIVE, "r:xz") as bundle:
    members = bundle.getmembers()
    if not members:
        raise SystemExit("source archive is empty")
    for member in members:
        path = PurePosixPath(member.name)
        if "\\" in member.name or path.is_absolute() or ".." in path.parts:
            raise SystemExit(f"unsafe archive path: {member.name}")
        if not path.parts or path.parts[0] != "crates":
            raise SystemExit(f"unexpected archive root: {member.name}")
        if not (member.isdir() or member.isfile()):
            raise SystemExit(f"unsupported archive member type: {member.name}")
    bundle.extractall(BUILD, members=members, filter="data")

for name in ("core", "protocol"):
    source = ROOT / "crates" / name
    if not source.is_dir():
        raise SystemExit(f"tracked crate source missing: {name}")
    shutil.copytree(source, BUILD / "crates" / name)

shutil.copy2(ROOT / "Cargo.toml", BUILD / "Cargo.toml")
print(f"Prepared isolated CI workspace; source archive SHA-256: {digest}")
