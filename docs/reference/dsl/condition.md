# `delvewright_dsl::condition`

The reference page for `crates/dsl/src/condition.rs`: the diagnostics-catalog row of every DW code this module declares. The catalog's shared rules are in [`compiler.md` §5](../compiler.md#5-diagnostics-catalog). The surface is the stage-5 `conditions[]` list (spec-0145 §1); how a clause is read is [`authored-content.md`](../authored-content.md), and how a gate reads a condition is the three views of [`delvec/compiler/flow.md`](../delvec/compiler/flow.md).

**The entry atom.** A clause `if block {{pos:<anchor>}} <id>[<property>=<value>]` — one bare id, exactly one property, no tag, no data — is read as an `entry` atom (spec-0148 §7, `ClauseAtom::Entry`, the atom table's row `block pos block`): `unless` asks for the other value where the property has two and is opaque where it has more. Whether the build confirms it — the cell holds the block as assembled and nothing may write it — is [`delvec/compiler/entry.md`](../delvec/compiler/entry.md).

**Standing.** A condition is story-only (every clause a `story` atom that lowers to the gate's terms), derived (no clause opaque) or opaque, by its own clauses (`ConditionRead::standing`); in a campaign, an opaque condition a play's `then` names is **stated** (spec-0147 §4.1, `Conditions::standing`, `Conditions::is_stated`). A stated condition is leaned on only where a step waits on it: to act, a `when` objective's or a `when` trigger's gate reads it as one term, `stated_term`, which a play performable there pays (`Lowered::stated_by`); to abstain it is absent; at a gate's `requires_conditions` it stays shut. `compiler::condition::install` tells the table which conditions the plays name, and `Conditions::of` refuses a table read before a play's `then` changed.

## Diagnostics

### DW1153 — a condition declared wrongly (`dsl::condition`; error; exit 1)

| Code | Meaning |
|------|---------|
| `DW1153` | **A condition declared wrongly** (spec-0145 §9), validation tier, over every `conditions[]` entry: an id that is not `condition/<kebab>` (at `/content/conditions/<i>/id`), an id a second entry repeats (at the second's `id`), an empty `test` (at `/content/conditions/<i>/test`). `dsl::condition::condition_checks` raises it; the same pass refuses a `requires_conditions` naming no declared condition (`DW0112`), a `player` condition at a gate read against the party (`DW0503`) and a condition whose own `story` terms cannot hold together (`DW0847`). |
