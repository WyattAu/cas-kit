#![no_main]

use cas_kit::PackIndex;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    // Bound input: an index is header + entries; 16 KiB covers every shape.
    let data = &data[..data.len().min(16384)];

    let path = std::env::temp_dir().join("cas-kit-fuzz-pack-index.idx");
    if std::fs::write(&path, data).is_err() {
        return;
    }
    // Arbitrary index bytes must load-or-Err, never panic: magic, version,
    // entry count, truncated or overlapping entries.
    if let Ok(index) = PackIndex::load(&path) {
        std::hint::black_box(&index);
    }
    let _ = std::fs::remove_file(&path);
});
