# `delvewright_dsl::confirm`

The reference page for `crates/dsl/src/confirm.rs`: the diagnostics-catalog row of every DW code this module declares. The catalog's shared rules are in [`compiler.md` §5](../compiler.md#5-diagnostics-catalog). The surface is the stage-5 `confirms[]` list and the `confirm` field of the acts that name one (spec-0156 §1); what a build emits for it is the `confirms[]` row of [`compiler.md` §3](../compiler.md#3-verb--emission-mapping).

## Diagnostics

### DW1198 and DW1199 — a question asked before an act (`dsl::confirm`; error; exit 1)

| Code | Meaning |
|------|---------|
| `DW1198` | **A question that cannot be asked as declared** (spec-0156 §7). A blank `question`, `yes` or `no`; a `yes` and a `no` that read the same; a `seconds` outside 10 to 300; or a confirmation no act names, which is never asked. Prescription: write the words, a value in range, or name the confirmation from the act it guards. |
| `DW1199` | **A `confirm` on something that cannot wait for its answer** (spec-0156 §7). A dialogue option that also opens a `next` page, which would come up over the chooser's screen after the party has answered; a `wipe` trigger, which nobody chose; or an option, an offer or a trigger with no effects, so the answer decides nothing. Prescription: put the question on the choice itself. |
