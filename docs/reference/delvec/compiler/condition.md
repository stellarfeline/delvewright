# `delvec::compiler::condition`

The reference page for `crates/delvec/src/compiler/condition.rs`: the diagnostics-catalog row of every DW code this module declares. The catalog's shared rules are in [`compiler.md` §5](../../compiler.md#5-diagnostics-catalog). A clause of a condition is read by the one command walk off its line `execute <clause>`, its names replaced by their stand-ins ([`authored-content.md`](../../authored-content.md)); `compiler::condition::check` judges every clause at `delvec validate`, and `compiler::condition::install` reads the conditions into the table the proofs take (`delvewright_dsl::Conditions`).

## Diagnostics

### DW1154–DW1158 — a condition's clauses and what rests on them (`compiler::condition`; error; exit 1)

| Code | Meaning |
|------|---------|
| `DW1154` | **A clause that is not one test** (spec-0145 §2), validation tier, over every clause of every condition: two clauses in one string, a modifier (`as`, `at`, `in`, `positioned`, `rotated`, `facing`, `align`, `anchored`, `on`, `summon`, `store`), a `run`, or `if function` / `unless function`. At `/content/conditions/<i>/test/<j>`. |
| `DW1155` | **A `party` condition that reads an executor or a position** (spec-0145 §2), validation tier, over every clause of every `party` condition: `@s`; a coordinate with `~` or `^`; and, in a selector that does not carry all of `x=`, `y=`, `z=`, `@p`, `@n`, a `sort=nearest`/`furthest` with a `limit=`, a `distance=`, any of `dx=`, `dy=`, `dz=`. One diagnostic per form, at the clause's pointer. A `player` condition may hold all of them. |
| `DW1156` | **A declared condition nothing reads** (spec-0145 §8), validation tier, over every `conditions[]` entry: no gate's `requires_conditions` names it, no `when` objective waits on it, no `when` trigger watches it and no function under `content/` reads `{{score:condition/<id>}}`. A play's `then` is no reader (spec-0147 §11): a condition only a play names is inert, and the message says so. At `/content/conditions/<i>`. |
| `DW1157` | **An objective that rests on a condition the engine cannot lean on** (spec-0145 §5.1), validation tier, over every objective: the gate arm — an objective whose `requires_conditions` names a condition that is not story-only, at the term's pointer — and the `when` arm — a `when` objective whose condition is opaque and stated by no play, at its `condition`; the message names the condition, its standing and its clauses that are not a `story` atom, and the remedy a play is. A gate never leans on a stated condition (spec-0147 §4.1), so the gate arm refuses one, saying a play shows a condition comes true and never that it stays true. |
| `DW1158` | **A flag read by a range other than `matches 1`** (spec-0145 §4.2), validation tier, over every `story` atom on a flag in a condition. At the clause's pointer. |
