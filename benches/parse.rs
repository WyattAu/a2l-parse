//! Criterion bench: A2L parse and model lookup at dataset scale.
//!
//! Real A2L descriptions run tens of MB; the checked-in test fixture is a
//! toy. This bench generates a realistic ~10 MB ASAP2 file — two MODULEs
//! with 16k CHARACTERISTIC + 16k MEASUREMENT blocks each, RECORD_LAYOUTs
//! and COMPU_METHODs, mirroring the `sample.a2l` vocabulary — built once
//! in a lazily-initialized static, so generation time never lands in the
//! measured section.

// Test/bench file: criterion_group! generates undocumented items, and bench
// bodies unwrap known-good fixtures by design.
#![allow(
    missing_docs,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing
)]

use criterion::{criterion_group, criterion_main, Criterion};
use std::hint::black_box;
use std::string::String;
use std::sync::OnceLock;

use a2l_parse::A2lProject;

/// Dataset-scale dimensions: 2 modules × (16k characteristics + 16k
/// measurements) ≈ 10 MB of ASAP2 text — a mid-size production ECU
/// description.
const MODULES: u32 = 2;
const CHARACTERISTICS_PER_MODULE: u32 = 16_000;
const MEASUREMENTS_PER_MODULE: u32 = 16_000;

/// The generated ~10 MB input, built exactly once on first use.
static INPUT: OnceLock<String> = OnceLock::new();

fn input() -> &'static str {
    INPUT.get_or_init(generate_a2l)
}

/// Generates the ASAP2 text. Deterministic by construction: every value is
/// derived from the block indices, no RNG involved.
fn generate_a2l() -> String {
    // ~64k blocks × ~160 B ≈ 10 MB; reserve the whole thing up front.
    let mut out = String::with_capacity(11 << 20);
    out.push_str("ASAP2_VERSION 1 61\nVERSION \"generated-bench\"\n");
    out.push_str("/begin PROJECT generated_bench \"Dataset-scale generated project\"\n");
    for m in 0..MODULES {
        out.push_str(&std::format!(
            "  /begin MODULE mod_{m} \"Generated ECU module {m}\"\n"
        ));
        out.push_str(
            "    /begin RECORD_LAYOUT RL_VALUE\n      FNC_VALUES 1 UWORD COLUMN_DIR DIRECT\n    /end RECORD_LAYOUT\n",
        );
        out.push_str(&std::format!(
            "    /begin COMPU_METHOD compu_m{m} \"Linear conversion\" LINEAR\n      \"%.3f\" \"unit\" COEFFS_LINEAR 0.01 0.0\n    /end COMPU_METHOD\n"
        ));
        for c in 0..CHARACTERISTICS_PER_MODULE {
            // u32 addresses spaced 4 bytes apart, 8-hex-digit form.
            let address = 0x1000_0000 + 4 * (m * CHARACTERISTICS_PER_MODULE + c);
            out.push_str(&std::format!(
                "    /begin CHARACTERISTIC calib_m{m}_c{c:05} \"Calibration parameter {c}\" VALUE 0x{address:08X}\n      RL_VALUE 0.0 compu_m{m} 0.0 100.0\n    /end CHARACTERISTIC\n"
            ));
        }
        for x in 0..MEASUREMENTS_PER_MODULE {
            let address = 0x3000_0000 + 4 * (m * MEASUREMENTS_PER_MODULE + x);
            out.push_str(&std::format!(
                "    /begin MEASUREMENT meas_m{m}_x{x:05} \"Measured quantity {x}\" UWORD\n      compu_m{m} 0.01 0.0 0.0 8000.0\n      ECU_ADDRESS 0x{address:08X}\n    /end MEASUREMENT\n"
            ));
        }
        out.push_str("  /end MODULE\n");
    }
    out.push_str("/end PROJECT\n");
    out
}

fn bench_parse(c: &mut Criterion) {
    c.bench_function("parse_generated_10mb", |b| {
        b.iter(|| A2lProject::parse(black_box(input())).unwrap());
    });
    // Post-parse model access: linear scan across one module's blocks.
    c.bench_function("lookup_characteristic_last", |b| {
        let project = A2lProject::parse(input()).unwrap();
        let last = CHARACTERISTICS_PER_MODULE - 1;
        b.iter(|| {
            black_box(project.module_by_name("mod_1"))
                .unwrap()
                .characteristic_by_name(&project, black_box(&std::format!("calib_m1_c{last:05}")))
        });
    });
}

criterion_group!(benches, bench_parse);
criterion_main!(benches);
