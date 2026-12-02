# `delvec::compiler::authored::harm`

The reference page for `crates/delvec/src/compiler/authored/harm.rs`: the diagnostics-catalog row of every DW code this module declares. The catalog's shared rules are in [`compiler.md` §5](../../../compiler.md#5-diagnostics-catalog). Harm written by a campaign's own content (spec-0148 §10) is judged here. A player is harmed by content only inside a lethal volume the content deals: `hurt` is `execute as {{caught:<id>}} run damage @s <amount> [<type>]`, with or without `at` or `by`, the amount literal and the type one of `DamageKind::ALL`; `strike` is a `summon` of a type the body table classes `strikes`, at a named or offset place inside such a volume. A `damage` or `kill` of a selector that reaches only bodies the content made is `change-own` and admitted; a `kill` that may reach a member is `DW1149` (it passes a held totem); one that may reach a body the engine owns is `DW1150`. A lethal volume the content deals is held to something that harms in it.

## Diagnostics

### DW1174 — harm outside a declared hazard (`compiler::authored::harm`; error; exit 1 at validate, and at the build for a strike's place)

| Code | Meaning |
|------|---------|
| `DW1174` | **Harm written by content that can reach a member outside a hazard the campaign declared** (spec-0148 §10, §12), over every `damage` clause and every `summon` of a striking type in every authored function: a `damage` whose target may reach a member and is not `@s` under the line's own `execute as {{caught:…}}`; a damage type outside `DamageKind::ALL`, which may pass a held totem; an amount that is not literal; a striking body made at a computed position (validate) or, at the build, at a cell no volume the content deals holds (`authored::harm::strike`, the cell resolved through `names::expand` and the volume's box). Raised at the line, naming the remedy: declare the volume with `dealt_by: content` and aim the line at its caught members, or send a blow at a beat through the story's own `damage` effect. |

### DW1175 — a hazard the content deals that nothing harms in (`compiler::authored::harm`; error; exit 1 at validate)

| Code | Meaning |
|------|---------|
| `DW1175` | **A lethal volume the content deals in which nothing harms** (spec-0148 §10, §12), validation tier, over every `lethal_volumes[]` entry with `dealt_by: content`: no `damage` clause of the campaign's functions aims at its `{{caught:<id>}}` name — as the clause's target, or as the line's own `execute as` where the target is `@s` — and no clause `summon`s a type the body table classes `strikes` (`authored::harm::Dealt`, read from each line's write readings, never its text; which volume holds a striking body is the built world's, so a strike counts for the campaign). The engine emits no kill for such a volume, so as declared it hurts nobody: a declared thing that does nothing (ADR-0041 §4.8). Raised at `/content/lethal_volumes/<i>/dealt_by`, naming the line that would deal the harm. At the build the strike arm is per volume: a striking body counts only for the volume whose box holds the cell it is made at (`Dealt::strikes_in`). |
