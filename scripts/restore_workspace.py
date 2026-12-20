from pathlib import Path, PurePosixPath
import hashlib
import subprocess
import sys
import tarfile

root = Path(__file__).resolve().parents[1]
archive = root / "artifacts/dyersubstrateos-source-0.7.1-rc1.tar.xz"
checksum_file = Path(str(archive) + ".sha256")

if not archive.is_file() or not checksum_file.is_file():
    raise SystemExit("source archive or SHA-256 sidecar is missing")

parts = checksum_file.read_text(encoding="utf-8").strip().split()
if len(parts) != 2 or Path(parts[1]).name != archive.name:
    raise SystemExit("invalid SHA-256 sidecar format")
actual = hashlib.sha256(archive.read_bytes()).hexdigest()
if actual.lower() != parts[0].lower():
    raise SystemExit("source archive SHA-256 verification failed")

with tarfile.open(archive, mode="r:xz") as bundle:
    members = bundle.getmembers()
    if not members:
        raise SystemExit("source archive is empty")
    for member in members:
        name = member.name
        path = PurePosixPath(name)
        if "\\" in name or path.is_absolute() or ".." in path.parts:
            raise SystemExit(f"unsafe archive path: {name}")
        if not path.parts or path.parts[0] != "crates":
            raise SystemExit(f"unexpected archive root: {name}")
        if not (member.isdir() or member.isfile()):
            raise SystemExit(f"unsupported archive member type: {name}")
    bundle.extractall(root, members=members, filter="data")

subprocess.run([sys.executable, str(root / "scripts/apply_source_fixes.py")], check=True)
print(f"Restored verified DyerSubstrateOS source bundle: {actual}")
