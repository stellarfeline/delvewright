# `delvewright_dsl::play`

The reference page for `crates/dsl/src/play.rs`: the diagnostics-catalog row of every DW code this module declares. The catalog's shared rules are in [`compiler.md` §5](../compiler.md#5-diagnostics-catalog). The surface is the stage-5 `plays[]` list (spec-0147 §1): a play's `id`, its `given` (the one `Guard`, a gate site of the consumer class `play`, read against the party), its `steps` (one input each, of the thirteen kinds `STEP_KINDS` lists with the fields each takes), its `then.condition`, its `within` ticks and a `note`. A step's `yields` is a stack site (`StackSiteKind::Yield`). A play emits nothing. A blow on a block is no kind: an adventure-mode player's strike on a block reaches no block's answer in the pinned game ([`authored-content.md`](../authored-content.md), *Record: a blow on a block*), so a step that states `strike-block` is refused by the parser as any unknown kind is (`DW0100`).

## Diagnostics

### DW1159 — a play declared wrongly (`dsl::play`; error; exit 1)

| Code | Meaning |
|------|---------|
| `DW1159` | **A play declared wrongly** (spec-0147 §11), validation tier, over every `plays[]` entry: an id that is not `play/<kebab>` (at `/content/plays/<i>/id`), an id a second entry repeats (at the second's `id`), no step (at `/content/plays/<i>/steps`), `within` below 1 (at `/content/plays/<i>/within`). `dsl::play::play_checks` raises it; the same pass refuses a `then` naming no declared condition, a `mount` naming no declared vehicle and a place or body field holding an id of neither kind (`DW0112`), and an item a step names that the pinned registry does not hold (`DW0143`). |

### DW1160 — a step that is not one input as written (`dsl::play`; error; exit 1)

| Code | Meaning |
|------|---------|
| `DW1160` | **A step that is not one input as written** (spec-0147 §11), validation tier, over every step of every play, at `/content/plays/<i>/steps/<j>`: a field its kind does not take, or a field its kind needs that is missing (the kinds and their fields are `dsl::play::STEP_KINDS`, the table the exported schema is written from); `granted` on a kind that has no result to apply (anything but `go`, `use-item`, `use-block`, `use-body`, `strike-body`); `granted` on an act that states no `yields`; `yields` on a kind that is no act; a `mount` while the body still rides, a `dismount` with no `mount` before it, a play that ends mounted (at the `mount`); a `sneak` with `held: false` that no step before it held; a use made holding a stack whose use in the air places a block — the `item` of a `use-item`, the `with` of a `use-block` or a `use-body`, when the item is one of `crates/dsl/data/item-use-places-block-1.21.11.json` (`dsl::play::item_use_places_block`, the items of `PlaceOnWaterBlockItem`: `minecraft:lily_pad`, `minecraft:frogspawn`), at the step: such a use is a player's write of Space (`docs/reference/authored-content.md`, *Record: what a step can change in the world*). A strike with the item makes no use and is silent. The parser reads a step with every field any kind takes, so a field of another kind reaches this code, which names the kind and what it takes; a field no kind takes is the parser's (`DW0100`). |

### DW1163 — a play for what the engine derives (`dsl::play`; error; exit 1)

| Code | Meaning |
|------|---------|
| `DW1163` | **A `then` over a condition the engine derives** (spec-0147 §3.1), validation tier, over every play whose `then` names a declared condition, at `/content/plays/<i>/then/condition`: the condition is story-only (every clause a flag or a datum read by its score) or derived (no clause opaque — a place is a leg the path proves, a held item a supply). A premise never stands where a derivation exists; the message names how the engine attains it. `dsl::play::play_checks` raises it. Asserted by `crates/delvec/tests/it/play_story.rs::a_then_over_a_derived_condition_is_dw1163`. |
