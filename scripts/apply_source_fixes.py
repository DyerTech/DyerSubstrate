from pathlib import Path
import re

root = Path(__file__).resolve().parents[1]
source_path = root / "crates/failsafe/src/lib.rs"
source = source_path.read_text(encoding="utf-8")

if "fn checked_atomic_increment(counter: &AtomicU64)" in source:
    if "#[derive(Debug, Default)]\nstruct BulkheadState" not in source:
        raise SystemExit("checked atomic helper exists but BulkheadState Debug correction is missing")
    if "fn checked_atomic_increment_never_wraps()" not in source:
        raise SystemExit("checked atomic helper exists but overflow regression test is missing")
    print("Source corrections already applied")
    raise SystemExit(0)

patterns = [
    (r"self\.sequence\.fetch_update\(Ordering::AcqRel, Ordering::Acquire, \|value\| value\.checked_add\(1\)\)", "checked_atomic_increment(&self.sequence)"),
    (r"self\.next_id\.fetch_update\(Ordering::AcqRel, Ordering::Acquire, \|value\| value\.checked_add\(1\)\)", "checked_atomic_increment(&self.next_id)"),
    (r"self\.next\.fetch_update\(Ordering::AcqRel, Ordering::Acquire, \|value\| value\.checked_add\(1\)\)", "checked_atomic_increment(&self.next)"),
]
for pattern, replacement in patterns:
    source, count = re.subn(pattern, replacement, source)
    if count != 1:
        raise SystemExit(f"expected exactly one match for source correction, found {count}: {pattern}")

source, count = re.subn(r"#\[derive\(Default\)\]\nstruct BulkheadState", "#[derive(Debug, Default)]\nstruct BulkheadState", source, count=1)
if count != 1:
    raise SystemExit("BulkheadState Debug correction did not match expected source")

helper = '''/// Atomically reserves one monotonically increasing identifier without wraparound.
/// Returns the previous value; leaves the counter unchanged at u64::MAX.
fn checked_atomic_increment(counter: &AtomicU64) -> Result<u64, ()> {
    let mut current = counter.load(Ordering::Acquire);
    loop {
        let next = current.checked_add(1).ok_or(())?;
        match counter.compare_exchange_weak(current, next, Ordering::AcqRel, Ordering::Acquire) {
            Ok(_) => return Ok(current),
            Err(observed) => current = observed,
        }
    }
}
'''
anchor = "use std::time::{SystemTime, UNIX_EPOCH};\n"
if anchor not in source:
    raise SystemExit("expected time import anchor not found")
source = source.replace(anchor, anchor + "\n" + helper, 1)

source += '''

#[cfg(test)]
mod atomic_counter_tests {
    use super::*;

    #[test]
    fn checked_atomic_increment_never_wraps() {
        let counter = AtomicU64::new(u64::MAX);
        assert!(checked_atomic_increment(&counter).is_err());
        assert_eq!(counter.load(Ordering::Acquire), u64::MAX);
        let normal = AtomicU64::new(41);
        assert_eq!(checked_atomic_increment(&normal), Ok(41));
        assert_eq!(normal.load(Ordering::Acquire), 42);
    }
}
'''
source_path.write_text(source, encoding="utf-8", newline="\n")
print("Applied 3 checked atomic counter replacements, BulkheadState Debug, and overflow regression test")
