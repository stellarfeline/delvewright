# spec-0154: A `when` objective states where it happens — the compass and the highlight read it, and nothing else does

- **Status**: Proposed
- **Ground**: written against `dsl 0.95.0`, `critical-path.json` format 25, read for: `Objective::When`, `Objective::compass`, `Objective::highlight` and `Objective::tracked` in `crates/dsl/src/quest/objective.rs`; `guide`, `aim_call` and `wave_aim_lines` in `crates/delvec/src/compiler/emit/guidance.rs`; `objective_place` and `check_highlights` (`DW1016`) in `crates/delvec/src/compiler/promise.rs`; `required_anchors_for_area` in `crates/delvec/src/compiler/plan/anchors.rs`.
- **What it is for**: an objective that waits on a condition stands nowhere, so while a player follows it the compass spins: *use the lamp cord* points at no cord, *defeat the townsfolk still standing* at no townsfolk. The author knows where the task is and has no word to say it in.
- **Numbers**: spec `0154`. No new DW code: every refusal below lands on a rule the tree has. The critical path does not move, so its format does not.
- **Non-goals**: a place that completes anything (that is a `reach-anchor`); a region or an entity selector as a target; a target read out of the condition's own tests; a refusal for an objective that states none.

## 1. The surface **[authored]**

A `when` objective takes three optional fields.

**`where`** — one of four forms, in the words the other kinds name their own target in:

| form | the needle |
|---|---|
| `{"anchor": "anchor/x"}` | points at the anchor's cell, as a `reach-anchor`'s |
| `{"npc": "npc/x"}` | follows the NPC's body, as a `talk-to`'s |
| `{"wave": "wave/x", "anchor"?: "anchor/y"}` | follows the wave's living body nearest the player, as a `kill`'s; while none lives, points at `anchor`, or at the wave's own anchor when `anchor` is absent |
| `{"waves": ["wave/x", …], "anchor": "anchor/y"}` | follows the living body nearest the player of any wave of the list; while none lives, points at `anchor` |

**A list of places.** One step can be about another place in another state of the story, so `where` is one of the forms above, or an ordered list of them, each entry with an optional `when` in the gate words an effect's `when` takes:

```json
"where": [
  { "when": { "requires_state": [ { "state": "state/year-later", "op": "at-least", "value": 1 } ] }, "anchor": "anchor/later-quay" },
  { "anchor": "anchor/quay" }
]
```

The needle takes the first entry whose gate holds, re-read on the clock a live target is. No entry after one with no gate is ever reached, so a list ends with its ungated place; where every entry is gated and none holds, the needle has no target and spins. The gate is read of the party, so a datum of one player's is refused in it (`DW0503`). One place takes the same `when`, and is a list of one.

Each form is closed: a key of another form, an empty `waves`, a `waves` with no `anchor` and an empty list fail to parse. Several waves have no one anchor of their own, which is why the fourth form requires one and the third does not.

**`compass`** — `shown` or `hidden`, as on every other kind. Absent, the campaign's `guidance.compass`.

**`highlight`** — `{"within": n}`, as on a `talk-to` and a `kill`: it lights the NPC or the one wave `where` names. A list, or a place under a gate, names no one body, so it takes none.

## 2. Guidance alone reads it **[authored]**

`where` completes nothing: the objective completes when its condition holds, wherever the party stands. It is no premise of any proof, moves no step of the critical path, and is no evidence that a body can reach the place it names. The one thing it owes the build is that its anchor exists: an anchor it names is one the area's layout provides, as an objective's anchor is.

`where` absent is the behaviour before this spec: the needle points at the cell the critical path performs the objective from, where its condition puts a body in a place, and spins otherwise.

## 3. Emission

- An anchor is a cell target, a body and a wave are live targets, re-aimed on the clock the other kinds' are.
- One wave is asked by its own tag, byte for byte the aim a `kill` has. Several are asked as one: a selector names no union of tags, so for the length of one aim each wave's living bodies take one shared tag, the nearest of them is picked, and the tag is taken off again.
- A list is one function: an `execute <gate> run return run <aim>` per entry in order, ending with the ungated entry's aim or with the spin.
- The generated compass and highlight templates cover a `when` as they cover the kinds whose targets it borrows.

## 4. The report

The build prints one line, zeroes included:

```
compass targets: N objective(s) followed, M with nothing to point at — the needle spins on obj/a, obj/b: state `where` on each, or `compass: hidden`; K whose every place is gated — the needle spins on obj/c while no gate holds: end each `where` with a place under none
```

*Followed* is every objective the compass may offer. An objective whose `compass` is `hidden` is offered to nobody and is not counted. The line reports; it refuses nothing.

## 5. Refusals

| what is wrong | code |
|---|---|
| `where` names an NPC no stage declares | `DW0112` |
| `where` names an anchor the quest's area does not provide | `DW0142` |
| `where` names a wave no stage declares | `DW0170` |
| `where` names a wave nothing spawns | `DW0171` |
| `highlight` beside a `where` of an anchor, of several waves, of a list or under a gate, or beside none | `DW1016` |
| a gate of a list reads a datum of one player's | `DW0503` |

Each lands at the key that holds the name.

## 6. The gallery

`obj/raise-the-seal` states an NPC and a `highlight`; `obj/hear-the-hall-fall-quiet` states a list, the muster's own ground while it stands there and then two waves and their anchor; `obj/land-the-spark` a wave with an anchor of its own choosing; `obj/hit-the-target` an anchor; `obj/stand-on-the-plate` is `compass: hidden`.

## 7. Acceptance criteria

Each named test is in `crates/delvec/tests/it/when_place.rs`.

1. `an_anchor_is_a_place_the_compass_points_at`, `an_npc_is_a_body_the_compass_follows`, `a_wave_is_followed_by_its_nearest_living_body` and `several_waves_are_followed_as_one` hold §1's four rows by the emitted functions; the third reds when a stated anchor is dropped for the wave's own.
2. `a_where_moves_guidance_and_nothing_else`: the exported path is byte-identical with and without a `where`, and no function moves but the compass's own and the `load` line that declares the chain length.
3. `an_objective_with_no_target_is_listed_and_a_hidden_one_is_not` holds §4.
4. `a_highlight_lights_the_body_its_where_names` and `a_where_naming_nothing_is_refused_at_its_key` hold §5.
5. `crates/dsl/tests/it/whereabouts.rs::a_where_of_no_form_is_refused` holds the closed forms of §1, of the parser and of the published schema alike.
6. `a_list_points_at_the_first_place_whose_gate_holds` holds the list, its last entry and its line in the report; `v10_state_emit.rs` and `gate_consumers.rs` hold its gate to the rule every gate consumer keeps.
7. The gallery binds every unit the schema gains (`check-gallery-coverage.py`), and builds.
