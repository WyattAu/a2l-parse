# AGENTS.md: a2l-parse

<!-- gen-agents-md v1 managed: begin (regenerate with scripts/gen-agents-md.py) -->
Generated 2026-12-09 from engineering-standards/estate.yml.

**What this is**: ASAP2/A2L parser.

| Registry | |
|---|---|
| area | data |
| status | support |
| crates.io | `a2l-parse` |
| site | <https://a2l-parse.wyattau.com/> |
| docs tier | k |

**Canon**: validation ladder and invariants live in engineering-standards/
AGENTS.md; fleet rules in ~/.config/opencode/instructions/; key pattern
in the estate-keys skill. Dogfood before writing: `gh search code --owner WyattAu`.
<!-- gen-agents-md v1 managed: end -->

<!-- hand-authored: preserved on regeneration -->
## Hard rules

- (repo-specific rules; what would break if an agent ignored them?)

## Known traps

- (lessons that cost real debugging time)
<!-- end hand-authored -->


## Where the truth lives

| Concern | File |
|---|---|
| Changelog | `CHANGELOG.md` |
| Crate manifest | `Cargo.toml` |
| Dependency audit config | `deny.toml` |
| Pattern adoption | `PATTERN_ADOPTION.md` |
| Security policy | `SECURITY.md` |
| Supply chain audits | `supply-chain/` |
| Test suites | `tests/` |
