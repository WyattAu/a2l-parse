# Changelog

All notable changes to this project will be documented in this file.
Format: [Keep a Changelog](https://keepachangelog.com/en/1.1.0/); versioning:
[SemVer](https://semver.org/).

## [0.2.0]: 2026-12-09

Breaking release: borrowed-lexer tokens + interned identifiers (audit
2026-12-09 wave 2). The lexer's identifier tokens now borrow their text
from the source (`&str`), and the AST's identifier fields hold `Sym`
handles into one arena per database — no per-token `String` allocation
anywhere in the parse path.

### Changed

- **Breaking AST**: identifier fields are interned handles now:
  `A2lProject::project`, `A2lModule::name`, `Characteristic`
  `name`/`deposit`/`conversion`, `Measurement` `name`/`conversion`,
  `RecordLayout::name`, and `CompuMethod` `name`/`tab_ref` hold `Sym`/
  `Option<Sym>`. Read them back through the new
  `name(&project)`-style accessors (returning `&str`) or
  `A2lProject::string`. Quoted payload fields (`CompuMethod::unit`)
  stay owned `String`s.
- **Breaking lookups**: `A2lModule`'s `*_by_name` methods take the
  owning `&A2lProject` (`characteristic_by_name(&project, "name")`) to
  resolve candidate names through the arena.
- **Breaking lexer**: `TokenKind::Ident`/`Slash` hold `&'a str` (was
  owned `String`); `TokenKind::Str` keeps its owned `String` (escapes
  decode to a non-contiguous form).
- **Breaking error**: `A2lError::InputTooLarge { len }` rejects sources
  over `u32::MAX` bytes — arena spans are `u32`-addressed; no realistic
  A2L approaches the bound.
- Databases stay constructible by hand: `Interner` (with
  `intern`/`resolve`) and `Sym` are public, and `A2lProject` carries a
  public `interner` field. `Sym` is meaningful only for the interner
  that produced it; resolution is total (foreign handles read as `""`).

### Performance

- `parse_generated_10mb` (2 modules × 32k blocks): the borrowed-lexer +
  interning combination removes ~1M per-token `String` allocations and
  the per-field `to_owned()` copies: 119 ms → TBD (−TBD %) on the same
  machine, back to back.

[0.2.0]: https://github.com/WyattAu/a2l-parse/releases/tag/v0.2.0

## [0.1.0]: 2026-10-04

Initial release: L1 substrate, zero estate deps, zero runtime deps,
`no_std` + `alloc`.

### Added

- **Data model**: `A2lProject::parse`: PROJECT/MODULE hierarchy with
  `module_by_name`; `Characteristic` (Value/Curve/Map/ValBlk/Ascii,
  address, deposit, max_diff, conversion, limits) with
  `characteristic_by_name`; `Measurement` (all ten ASAP2 datatypes,
  `ECU_ADDRESS`, conversion) with `measurement_by_name`; `RecordLayout`
  (`FNC_VALUES` position/datatype); `CompuMethod`
  (LINEAR/RAT_FUNC/TABLE/IDENTITY, `COEFFS`, `COEFFS_LINEAR`,
  `COMPU_TAB_REF`, unit) with `record_layout_by_name` /
  `compu_method_by_name` and `to_linear()` raw→physical reduction.
- **Parser**: keyword-driven, block-structured (`/begin … /end`) with
  skip-tolerance for unknown optional keywords, unknown sub-blocks, and
  `IF_DATA`-style brace bodies; `MAX_DEPTH` nesting guard; typed errors
  with 1-based line numbers ([`A2lError`]: 12 exhaustive variants incl.
  `UnterminatedString`, `UnterminatedBlock`, `BlockMismatch`,
  `InvalidAddress`, `DepthLimitExceeded`).
- **Scanner**: hand-rolled lexer over `core`: decimal/hex/float literals
  with exponents, quoted strings with C-style escapes (multi-byte UTF-8
  safe), `/* */` and `//` comments, `get()`-only byte access.
- **Gates**: 5-property 500-case proptest battery, cargo-fuzz target
  `a2l_parse` with committed corpus (found + fixed a UTF-8 boundary bug
  pre-release), miri, embedded (`thumbv7em-none-eabihf`), tier-a shared
  CI pinned to engineering-standards `main`, 93.8 % line coverage.

[0.1.0]: https://github.com/WyattAu/a2l-parse/releases/tag/v0.1.0
