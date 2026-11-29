# `delvewright_dsl::condition`

The reference page for `crates/dsl/src/condition.rs`: the diagnostics-catalog row of every DW code this module declares. The catalog's shared rules are in [`compiler.md` §5](../compiler.md#5-diagnostics-catalog). The surface is the stage-5 `conditions[]` list (spec-0145 §1); how a clause is read is [`authored-content.md`](../authored-content.md), and how a gate reads a condition is the three views of [`delvec/compiler/flow.md`](../delvec/compiler/flow.md).

## Diagnostics

### DW1153 — a condition declared wrongly (`dsl::condition`; error; exit 1)

| Code | Meaning |
|------|---------|
| `DW1153` | **A condition declared wrongly** (spec-0145 §9), validation tier, over every `conditions[]` entry: an id that is not `condition/<kebab>` (at `/content/conditions/<i>/id`), an id a second entry repeats (at the second's `id`), an empty `test` (at `/content/conditions/<i>/test`). `dsl::condition::condition_checks` raises it; the same pass refuses a `requires_conditions` naming no declared condition (`DW0112`), a `player` condition at a gate read against the party (`DW0503`) and a condition whose own `story` terms cannot hold together (`DW0847`). |
