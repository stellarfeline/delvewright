# `delvec::compiler::authored::harm`

The reference page for `crates/delvec/src/compiler/authored/harm.rs`: the diagnostics-catalog row of every DW code this module declares. The catalog's shared rules are in [`compiler.md` §5](../../../compiler.md#5-diagnostics-catalog). Harm written by a campaign's own content (spec-0148 §10) is judged here: a clause of class `harm` is refused (`DW1149`) until the forms `hurt` and `strike` are read, and a lethal volume the content deals is held to something that harms in it.

## Diagnostics

### DW1175 — a hazard the content deals that nothing harms in (`compiler::authored::harm`; error; exit 1 at validate)

| Code | Meaning |
|------|---------|
| `DW1175` | **A lethal volume the content deals in which nothing harms** (spec-0148 §10, §12), validation tier, over every `lethal_volumes[]` entry with `dealt_by: content`: no `damage` clause of the campaign's functions aims at its `{{caught:<id>}}` name — as the clause's target, or as the line's own `execute as` where the target is `@s` — and no clause `summon`s a type the body table classes `strikes` (`authored::harm::Dealt`, read from each line's write readings, never its text; which volume holds a striking body is the built world's, so a strike counts for the campaign). The engine emits no kill for such a volume, so as declared it hurts nobody: a declared thing that does nothing (ADR-0041 §4.8). Raised at `/content/lethal_volumes/<i>/dealt_by`, naming the line that would deal the harm. |
