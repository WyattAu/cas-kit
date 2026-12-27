# AGENTS.md; cas-kit

<!-- gen-agents-md v1 managed: begin (regenerate with scripts/gen-agents-md.py) -->
Generated 2026-12-09 from engineering-standards/estate.yml.

**What this is**: Content-addressed store.

| Registry | |
|---|---|
| area | data |
| status | core |
| crates.io | `cas-kit` |
| site | https://cas-kit.wyattau.com/ |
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
| Behavior requirements | `REQUIREMENTS.md` |
| Claims inventory | `CLAIMS.md` |
| Threat model | `THREAT-MODEL.md` |
| Security policy | `SECURITY.md` |
| Crate manifest | `Cargo.toml` |
| Implementation | `src/` |
| History | `CHANGELOG.md` |
