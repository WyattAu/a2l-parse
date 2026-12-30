//! Allocation budget for one parse over a generated A2L corpus, with the
//! estate rt-kit allocation plane (ADR-0027): `alloc-kit` owns the counting
//! allocator (replacing this test's former hand-rolled `Counting` GlobalAlloc
//! and its unsafe impl), `rt-alloc-meter` composes the before/after snapshots
//! into the catalog quantities — P-17 allocation rate per parsed measurement,
//! P-18 live-set delta, P-19 churn — and the committed `alloc_probe.budget`
//! is the ceiling.
//!
//! Probe-only: `alloc-kit` wraps the system allocator; the library itself
//! stays unsafe-free.

#![allow(clippy::expect_used, clippy::panic)] // test assertions (house convention: tests/parse.rs)

use alloc_kit::Snapshot;
use rt_alloc_meter::{AllocRate, Churn, LiveSet, WorkUnit};

#[global_allocator]
static TRACKING: alloc_kit::Tracking = alloc_kit::Tracking;

fn gen_a2l(modules: usize, measurements: usize) -> String {
    let mut s = String::from("ASAP2_VERSION 1 61\n/begin PROJECT Probe \"\"\n");
    for m in 0..modules {
        s.push_str(&format!("/begin MODULE Mod_{m} \"\"\n"));
        for i in 0..measurements {
            s.push_str(&format!(
                "  /begin MEASUREMENT Sig_{m}_{i} \"desc\" UBYTE NO_COMPU_METHOD 1 0 0 255\n    ECU_ADDRESS 0x{:X}\n  /end MEASUREMENT\n",
                0x1000 + i
            ));
        }
        s.push_str("/end MODULE\n");
    }
    s.push_str("/end PROJECT\n");
    s
}

#[test]
fn parse_allocations_respect_the_committed_budget() {
    let input = gen_a2l(20, 200);

    // Warmup keeps lazy init (interner, error formatting) outside the
    // measured window, mirroring flagsd's MS-4 gate.
    let warm = a2l_parse::A2lProject::parse(&input).expect("generated corpus parses");
    let units = warm
        .modules
        .iter()
        .map(|m| m.measurements.len())
        .sum::<usize>();
    drop(warm);

    // The measured window is self-contained: the corpus is pre-built, so
    // every counted allocation belongs to the parse itself.
    alloc_kit::reset();
    let a2l = a2l_parse::A2lProject::parse(&input).expect("generated corpus parses");
    std::hint::black_box(&a2l);
    let curr = alloc_kit::snapshot();

    // P-17: allocation rate per parsed measurement. The committed budget is
    // the ceiling; the rate makes the per-unit cost explicit in the failure
    // message instead of a bare count.
    let zero = Snapshot {
        total_allocs: 0,
        live_allocs: 0,
        live_bytes: 0,
    };
    let unit = WorkUnit::new(
        "a2l_measurement",
        u64::try_from(units).expect("count fits u64"),
    );
    let rate = AllocRate::between(zero, curr, unit);
    let churn = Churn::between(zero, curr, unit);
    let live = LiveSet::from(curr).delta_from(LiveSet::from(zero));

    let budget_path = std::path::Path::new(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/alloc_probe.budget"
    ));
    let budgets = alloc_kit::load_budget_file(budget_path).expect("budget file loads");
    let (name, budget) = budgets
        .iter()
        .find(|(n, _)| n == "a2l-parse-corpus-parse")
        .expect("a2l-parse-corpus-parse entry");
    budget
        .check(name, curr)
        .unwrap_or_else(|v| panic!("{v}; snapshot {curr:?}"));

    // Rate/churn/live-set ceilings, asserted with the per-unit number in the
    // message so a regression names the leak, not just the total.
    let max_per_measurement = 4.0;
    assert!(
        rate.allocs_per_unit().unwrap_or(f64::INFINITY) <= max_per_measurement,
        "allocation rate {} allocs/measurement exceeds the {max_per_measurement} ceiling ({} allocs over {units} measurements)",
        rate.allocs_per_unit().unwrap_or(f64::NAN),
        rate.allocs(),
    );
    assert!(
        churn.frees_per_unit().unwrap_or(f64::INFINITY) <= max_per_measurement,
        "churn {} frees/measurement exceeds the {max_per_measurement} ceiling",
        churn.frees_per_unit().unwrap_or(f64::NAN),
    );
    // P-18: live-set ceiling over the retained parse result (~70 B per
    // measurement at steady state); a blowup here means the model or its
    // interner retained unbounded scratch.
    assert!(
        live.bytes() <= 1024 * 1024,
        "live set grew by {} bytes for the retained parse result; the model or interner retained unbounded scratch",
        live.bytes(),
    );

    println!(
        "ALLOCS={} allocs/measurement={:.1} frees/measurement={:.1} live_delta={}B units={units} input_bytes={}",
        rate.allocs(),
        rate.allocs_per_unit().unwrap_or(f64::NAN),
        churn.frees_per_unit().unwrap_or(f64::NAN),
        live.bytes(),
        input.len(),
    );
}
