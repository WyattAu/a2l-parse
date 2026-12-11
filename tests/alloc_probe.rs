//! Allocation probe for the parser: counts heap allocations for parsing a
//! generated A2L corpus (audit 2026-12-09 wave 2 evidence).
#![allow(unsafe_code)] // probe-only counting allocator; the library stays unsafe-free
#![allow(clippy::expect_used)] // test assertions (house convention: tests/parse.rs)

use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

struct Counting;

static ALLOCS: AtomicUsize = AtomicUsize::new(0);

// SAFETY: pure delegation to System with a counter increment.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        ALLOCS.fetch_add(1, Relaxed);
        // SAFETY: delegation to the system allocator with the same layout.
        unsafe { System.alloc(layout) }
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        // SAFETY: the pointer/layout pair came from System.alloc above.
        unsafe { System.dealloc(ptr, layout) }
    }
}

#[global_allocator]
static A: Counting = Counting;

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
fn parse_allocations() {
    let input = gen_a2l(20, 200);
    ALLOCS.store(0, Relaxed);
    let a2l = a2l_parse::A2lProject::parse(&input).expect("generated corpus parses");
    let allocs = ALLOCS.load(Relaxed);
    println!(
        "ALLOCS={allocs} modules={} measurements={} input_bytes={}",
        a2l.modules.len(),
        a2l.modules
            .iter()
            .map(|m| m.measurements.len())
            .sum::<usize>(),
        input.len()
    );
}
