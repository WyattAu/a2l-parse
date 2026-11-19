# PATTERN_ADOPTION

Relationship of a2l-parse to the WyattAu pattern canon
(WyattAu/pattern-standards, `references/catalog.md`). Statuses and row
format follow `references/adoption-format.md`. a2l-parse is an L1
substrate library: a `no_std` A2L/ASAP2 parser with zero runtime
dependencies and no I/O of any kind.

| Pattern | Status | Evidence |
|---|---|---|
| T1 | adopted | src/model.rs:29 (`A2lProject::parse` turns boundary input into the typed model once; interior code only sees constructed values, and every failure is the exhaustive `A2lError` at src/error.rs:14) |
| T13 | adopted | src/lib.rs:80 (the whole crate is the pure core: `no_std`, zero runtime dependencies, no I/O; hosts own the shell, and the test suites assert on plain inputs with no mocks, dev-deps are proptest only per Cargo.toml:31) |
| P64 | adopted | tests/properties.rs:53 (5 proptest invariants at 500 cases: address round-trips in hex and decimal, datatype round-trips, ordering, coefficient reduction) |
| P67 | partial | fuzz/fuzz_targets/a2l_parse.rs:9 (libFuzzer target: parse totality plus model-consistency oracle), fuzz/corpus/a2l_parse/ (checked-in corpus), .github/workflows/ci.yml:31 (30 s smoke on push, PR, and weekly cron); the nightly enlarged-case soak (`PROPTEST_CASES=4096`) required by the adoption format is not yet scheduled, target 2027-Q1 |
| P68 | adopted | tests/properties.rs:28 (`characteristic_doc` and `measurement_doc` builders render whole documents from generated fields; no shared mutable fixtures) |
| P70 | adopted | src/parser.rs:148 (`skip_balanced` skips unknown optional keywords and unknown balanced `/begin` blocks; vendor extensions such as IF_DATA and AXIS_DESCR parse instead of failing, per src/lib.rs:9) |
| P37 | n/a | one-shot deterministic parse with no upstream retry loop to repair ahead of; tolerance-by-skip is declared under P70, and malformed required syntax yields a typed error rather than a minimal edit |
| P116 | n/a | library crate with no upload or file-ingestion surface; hostile-input defense is the nesting bound at src/parser.rs:25 (`MAX_DEPTH`), deny-level panic lints at Cargo.toml:43, and the P67 fuzz target, which are parser-bound mechanisms, not upload hardening |
