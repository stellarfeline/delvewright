# spec-0145: A condition is how content reaches the story — a declared test in the game's own `execute` clauses, kept by the engine as one value every gate, one objective and one trigger read, leaned on by a proof only where the engine derives how it comes true, and otherwise read at its worst for the claim in hand

- **Status**: Proposed
- **Depends on**: ADR-0041 (Draft), whose second step this is; spec-0144, whose `content/`, names, command walk and write classes it reads and whose refusals it widens nowhere.
- **Ground**: written against `main` at `32339a909` (`dsl 0.90.0`), read for: `crates/dsl/src/gate.rs` (`Gate`, `GateConsumer`, `for_each_gate`, `DatumSet`, `conjunction_contradictions`), `crates/dsl/tests/it/gate_consumers.rs` (`GATE_SITES`), `crates/dsl/src/state.rs` (`StateDecl`, `StateScope`, `StateCounts`, `CensusOf`, `StateCompare`), `crates/dsl/src/trigger.rs` (`EnvTrigger`, `TriggerOn`, `TriggerAudience`), `crates/dsl/src/quest/objective.rs` (`Objective`), `crates/dsl/src/quest/effect.rs` (`Guard`), `compiler::flow` (the module record, `solve_with`, `state_gates`, `item_debts`, `trigger_debts`, `census_feeds`) and `flow::story` (`story_debts`, `deed_performable`), `compiler::nav::counted` (`check_censuses`, `seat_reaches`), `compiler::authored` (`names`, `function`), `compiler::reserved`, `compiler::writes`, `compiler::commands` (`parse_line`, `selectors`), `emit::trigger::press_criterion`, `crates/delvec/data/commands-1.21.11.json`, `crates/delvec/data/registries-1.21.11.json`, `docs/reference/authored-content.md`, `docs/reference/delvec/compiler/flow.md`, `docs/reference/delvec/compiler/seeding.md`, `docs/reference/dsl/state.md`, the `state[].counts` and `interact` records of `docs/reference/compiler.md`; ADR-0041 §2, §4.2 to §4.4, §4.8, §6 and §8; spec-0039, spec-0144.
- **What it is for**: a side game keeps its own score in the campaign's functions, and the story answers when the score is reached; a task finishes when the party stands in a place holding a thing, with no verb written for that pair; a line of dialogue is offered only while a script's own state allows it. After this spec a campaign states each of these as one declared test, and the engine's part is to keep it, hand it to every surface that asks "may this happen yet", and refuse a build only where something the story needs rests on a test the engine cannot derive.
- **Research**: no craft question is decided here. Every rule states whether it is **[read]** (from data the repository vendors or from a record in `docs/reference/`, with the read site), **[authored]** (a decision of this spec) or **[unsupported]** (a statement about the pinned game that nothing in the tree establishes; §12 lists each with the round that owes its reading).
- **Numbers**: spec `0145`; `dsl_version` `0.91.0`; `DW1153` to `DW1158`, six used (§9); `DW1159` to `DW1164` are returned unused.
- **Non-goals**: plays, trials and premises (ADR-0041 steps 3 and 4); any authored write to the world, a body, a holding or a harm, which spec-0144 refuses and this spec leaves refused (step 6); a block atom, read or attained (step 6, §4.4); a body the engine does not own as a read atom (step 3, §4.4); a condition read from a JSON resource; a condition over another condition; disjunction.

## 1. What a condition is **[authored, under ADR-0041 §4.4]**

A condition is a declared object of the stage-5 document, beside `state[]` and `triggers[]`:

```
conditions[] { id: "condition/<kebab>", subject: "party" | "player", test: [ "<clause>", … ], note? }
```

- `id` is a `ConditionId`, unique in the campaign. A malformed or repeated id, or an empty `test`, is `DW1153`.
- `test` is a conjunction: the condition holds when every clause holds. A clause is one conditional clause of the game's own `execute`, written as the game writes it and beginning `if` or `unless`: `if score #laps kb.race matches 3..`, `unless entity @e[type=minecraft:pig,{{within:area/pen}}]`. Names (spec-0144 §4) are written where a coordinate, a box, a body or an id of the campaign's would stand.
- `subject` states who the condition is a fact about, as a datum states its scope, with no default. A `party` condition is one value for the party, tested with no executor and at no position the format promises. A `player` condition is one value per member, tested as that member at that member's place.
- `note` is free prose for the author's own record, as `state[].note` is; no check reads it and no player sees it.
- A condition belongs to no verb. It is declared once and referenced by id from the three places §5 states. A reference to an id no `conditions[]` entry declares is `DW0112`, as for any other reference.

There is no negated reference and no disjunction. Polarity is the clause's own (`unless`), so a second polarity at the reference would be a second way to say one thing; a campaign that wants either of two tests declares both and gates two things.

## 2. What a clause may be

**[read]** The pinned command tree (`crates/delvec/data/commands-1.21.11.json`) holds, under `execute if`, twelve kinds of test — `biome`, `block`, `blocks`, `data`, `dimension`, `entity`, `function`, `items`, `loaded`, `predicate`, `score`, `stopwatch` — reaching 21 clause ends (`blocks` two, `data` three, `items` two, `score` six, the others one each; a number to verify), and the same twelve under `execute unless`. Every one of them redirects to `execute`, so a clause is a thing the tree ends at.

**[authored]** A clause is judged by the one walk of spec-0144 §5.1, on the line `execute <clause>` with each name replaced by its stand-in at `delvec validate` and by its expansion at `delvec build`:

- **validity**: a clause the tree does not parse at the pinned function level is `DW1147`, at the document pointer `/content/conditions/<i>/test/<j>`; an id no pinned registry holds and the campaign does not ship is `DW1148`; an unresolved name is `DW1146`. These are spec-0144's codes: one rule has one code whichever door raised it.
- **one test**: the parse is exactly one clause, whose path begins `execute if` or `execute unless` and ends at one of the clause ends above. A string holding two clauses, a modifier (`as`, `at`, `in`, `positioned`, `rotated`, `facing`, `align`, `anchored`, `on`, `summon`, `store`) or a `run` is `DW1154`. So is `if function` and `unless function`: the write-class table of spec-0144 §5.2 classes that clause `call`, a condition is a read and nothing else, and a script that computes sets a score of its own that a condition then reads. Where a clause has more than one parse, each is judged and the most adverse judgement stands, as in spec-0144 §5.1.
- **a `party` condition reads neither an executor nor a position** (`DW1155`): a selector `@s`; a coordinate written with `~` or `^`; and, in a selector that does not carry all of `x=`, `y=` and `z=` (whose origin is therefore where the clause runs), the selectors `@p` and `@n`, a `sort=nearest` or `sort=furthest` with a `limit=`, a `distance=`, or any of `dx=`, `dy=`, `dz=`. Each is taken from the parse (the parse's `selectors()` and each argument's parser), never from the clause's text. A `{{within:…}}` name expands to all six arguments and is admitted. **[read: U2, in `docs/reference/authored-content.md`. A clause also reads the dimension it runs in and, in `if predicate`, a loot context whose origin and `this` are the source's; neither is refused: a delve plays in one dimension, and `if dimension` and `if predicate` are opaque.]** A `player` condition may hold any of them: its executor is the member and its position the member's.
- **macro text** (`$(`) has no meaning in a clause and does not parse as one; it is `DW1147`.
- **`if function` is no line's end.** The pinned tree's `execute if function <name>` node redirects and is not executable, so `execute if function …` does not parse; a clause the tree parses only with a `run` after it is read on the line it ships in, `execute <clause> run …`, and is `DW1154` when it is a function conditional, `DW1147` otherwise.

## 3. How the engine keeps a condition **[authored]**

The engine keeps each condition as a score of its own, under its reserved prefix (`compiler::reserved`), one holder for a `party` condition and each member for a `player` one: 1 while the condition holds and 0 while it does not. The compiler writes the test and its dispatch; the author writes no call into the engine (ADR-0041 §4.4).

- **The condition tick.** One emitted function runs every game tick, before every other reader of the tick, and for each condition in declaration order writes two lines: the score set to 0, then `execute <clauses> run` the score set to 1. For a `player` condition the two lines run `as` each member `at` that member. This is the two-line form the tree already emits for a census of riders **[read: the `state[].counts` record of `docs/reference/compiler.md`]**, chosen over `execute store success` because a store is written only when the chain reaches its end **[unsupported: U3]**, and a chain of two `if` clauses whose first fails would leave the last value standing.
- **`setup` seeds every condition to 0**, so no reader meets a missing entry (`DW0495`).
- **A cutscene holds a condition still.** A member the engine holds in a cutscene stands in spectator where the camera is **[read: the `cutscene` record of `docs/reference/compiler.md`]**, so the tick skips a `player` condition for that member, and skips every `party` condition while any member is so held; the value stays what it was. The member is told by the tag the census of riders already excludes.
- **A reader sees a value at most one tick old.** A function a `run` effect calls later in the same tick may change a score a clause reads; the condition follows in the next tick.
- **What it costs** is computed and stated: the tick's lines and the forks of their selectors are counted by `DW0984` in the tick's context, and the binding line (§10) prints the lines per tick.
- **What a clause over a score of the content's own means** **[read: `docs/reference/delvec/compiler/seeding.md`, measured on the pinned server]**: a score nothing has written is false to every `if` and true to every `unless`. A clause that reads an objective no line of the build creates is `DW0495`, reported at the clause's pointer as the author's, as spec-0144 §5.3 says of an authored line.

## 4. What the engine reads of a condition

### 4.1 Atoms, and the table **[authored; rows are §12's debt]**

Each clause is one **atom**. `crates/delvec/data/condition-atoms-1.21.11.tsv` gives every clause end under `execute if` a **reading**; a row is the path of node names under `execute if` and a reading, and serves both polarities, the polarity being the root literal. A clause end no row reaches is **opaque**, so the table is total by construction and an unmeasured form is never leaned on. A test holds the table to the pinned tree: every row is a path the tree holds; every row reads at least one clause end; the clause ends enumerated from the tree, the number read by a row and the number left opaque are printed with their denominator.

A row names a reading a clause *may* take; the clause takes it only in the form the row states, and is opaque in any other.

| Reading | Clause end | The form that is read | What it lowers to | Attained by |
|---|---|---|---|---|
| `story` | `score target targetObjective matches range` | the holder and objective are one `{{score:flag/<id>}}` or `{{score:state/<id>}}` name (§6); the range and polarity are a conjunction (§4.2) | a term of the gate: a flag required or forbidden, a `StateCompare` | the flow analysis (`compiler::flow`): the monotone solve for a flag, the walked path for a datum, the census a step performs for a counted datum |
| `place` | `entity entities` | `if`; the selector is `@a[{{within:<place>}}]`, or `@s[{{within:<place>}}]` in a `player` condition, with no other argument | a box a member stands in | the reach graph: a cell of the box a member's body occupies, reached at the step (§5.2) |
| `holding` | `items entity entities slots item_predicate` | `if`; the selector is `@a`, or `@s` in a `player` condition, with no argument; the slots are `weapon.mainhand` or `container.*`; the item predicate is one bare item id | an item the party holds | the supply the path already proves for a presented item (`Flow::item_debts`) |
| opaque | every other clause end, and every clause in a form no row reads | | nothing | nothing in this step (§4.4) |

**[read]** That a volume selector admits a body whose hitbox meets the box is what the census's own selector rests on (`emit::coords::box_selector_args`, the `state[].counts` record). That `if items entity @s weapon.mainhand <item>` tests the held stack is the `interact` objective's `requires_item` emission and its generated test; that `container.*` reaches every inventory slot is the class-apply test of `docs/reference/authored-content.md` (U6 there). **[read: U4, in `docs/reference/authored-content.md`: over several entities `if items entity` is true when any one of them holds a matching stack.]**

**Why each opaque kind is opaque, where the reason is a fact of the game.** A predicate file is a loot condition, and the pinned `loot_condition_type` registry holds `random_chance`, `time_check` and `weather_check` among its 19 entries **[read: `registries-1.21.11.json`]**: its truth can rest on a roll or on the clock, which nothing the party does attains, so a predicate is opaque whole and is never opened to look for the ones that are not. A score of the content's own is written by lines the engine does not follow (ADR-0041 §4.3, "nothing else"). `data` reads a body's or a block's or a storage's NBT, `biome`, `dimension` and `loaded` facts of a world the campaign does not write in this step, `stopwatch` a clock.

### 4.2 The story atom, exactly **[authored]**

- A flag is read as set or not: `if … matches 1` requires it, `unless … matches 1` forbids it. Any other range on a flag is `DW1158`: a flag has two values, and a test of the other one by number is false to a flag nothing has written **[read: seeding.md]**, which is not what its author means.
- A datum is read where the test is a conjunction of the four comparisons a gate has: `if … matches N` is `equals`; `N..` is `at-least`; `..N` is `at-most`; `N..M` is both; `unless … matches N` is `not-equals`; `unless … matches N..` is `at-most N-1` and `unless … matches ..N` is `at-least N+1`, by `DatumSet::forbid`, the one negation. `unless` of a two-sided range is either of two things and is opaque. A comparison of two holders is opaque.
- A `player`-scoped datum expands to the executing member's own score, so a `party` condition that reads one has no member to read it of: `DW0503`, which asks the site.
- The lowered terms are the gate's own terms wherever the condition stands, to every rule that reads a gate: a condition whose own terms cannot hold together, or cannot hold with the terms of the gate that requires it, is `DW0847`; a datum a condition reads is read (`DW0502`), and one no verb writes is `DW0501`.

### 4.3 A condition's standing **[authored, under ADR-0041 §4.3]**

- A condition is **story-only** when every atom is a `story` atom.
- It is **derived** when no atom is opaque.
- It is **opaque** otherwise.

A proof **leans on** a condition where it rests a claim on the condition coming true. Where a condition may be leaned on is decided by the place it stands (§5), never by the author. A condition that is not leaned on is not refused: it is read at its worst for the claim in hand (§7), which is ADR-0041's bounded standing applied to the story.

### 4.4 Where the line falls against later steps

ADR-0041 §4.4 names five atoms the proofs know how to attain. This step reads three of them, and each of the others waits for the step that brings what attains it:

- **A block in a state at a named place** is attained by a dated write or by a player's input on an entry. The engine does not read an authored write of the world until step 6, the entry class is step 5's table, and proving a claim over one more state of the world has a cost ADR-0041 leaves unmeasured and owes before step 6. An `if block` clause is opaque here.
- **A body in a place** is read where the engine owns the body and the count already has a home: a census (`state[].counts`), read through a `story` atom on its datum and attained by the census proof (`nav::check_censuses`, `DW1089`). A selector over `@e` written in a clause is opaque: a body the engine does not own gets somewhere by a play (step 3).
- **An opaque atom needs a play that brings it about**, and there are no plays yet. So in this step nothing leans on an opaque condition, and where the story needs one the build refuses and says so (`DW1157`), which is the ADR's answer with its first remedy not yet built.

## 5. Where a condition stands

### 5.1 A term of the one gate **[authored]**

The gate (`crates/dsl/src/gate.rs`) gains its fourth field, `requires_conditions: [ConditionId]`, at every site that declares the other three — the `Guard` under an effect's, a lethal volume's and a pulse's `when` included — and at none other: the gate's sites are enumerated from the generated schema (`gate_consumers.rs`, 12 sites of 10 consumer classes at this revision, 13 once the `when` objective of §5.2 is a sixth objective kind), and a site that declares part of the gate and not the rest is that test's refusal. The gate is open when every listed condition holds beside its flags and comparisons.

- **Emission.** A condition term the gate leans on (story-only) is written as its lowered terms, the very flags and comparisons the proofs read, in the guard the emitter already writes for the gate; any other is one more `if score … matches 1` on the condition's score, on the party's holder or on `@s`. A story-only term written as the score would read the tick's value, at most one tick old (§3), so a line gated on a condition over a flag the same bundle sets a line earlier would be proven to fire and would not; written lowered, the guard and the proof read one state.
- **Subject.** A `player` condition is required only where the gate is read against an acting player; elsewhere it is `DW0503`, by the two closed sets that rule already asks (`GateConsumer::evaluates_per_player`, `EffectRootSite::runs_with_acting_player`). A `party` condition is required anywhere.
- **What is leaned on.** At a gate a proof leans on a condition only when it is story-only: its terms are then the gate's terms, exactly, and nothing new is asked of any proof. A condition with a `place` or a `holding` atom is not leaned on as a gate term: the gate would be open only while a member stands somewhere or holds something *and* the gated act is done elsewhere, and the engine has a way to drive that pair only where the standing is itself the step (§5.2). The remedy is always available and is in the message: make the standing a `when` objective before the step, and gate on what it sets.

### 5.2 A kind of objective: `when` **[authored]**

`{ "type": "when", "id": …, "condition": "condition/<id>" }` completes when its condition holds while it is pending. It carries what every objective carries about the story — `title`, `hint`, `record`, `clues`, `announcement`, `after`, the gate, `happening`, `limit` — and none of the fields that belong to an objective with a place of its own (`compass`, `highlight`, `stealth`, `ride`, `course`): a `when` has no anchor, and a task whose whole point is to arrive at an anchor is a `reach-anchor`.

- **Emission.** Polled on the tick under the objective's pending guard: with a `party` condition the objective completes for the party; with a `player` condition it completes as the first member whose own condition holds, who is the completing player to its bundle. It is a level, not an edge: an objective whose condition already holds when it activates completes then.
- **What is proven.** An objective is a claim (Completable, ADR-0041 §1), so its condition must be derived; an objective whose condition is opaque is `DW1157`. For a derived condition, at the objective's own step on every walked path: each `story` term holds there by the rules that already judge the objective's own gate (a flag by the solve and the path's debts, a datum by `Flow::state_gates` and `DW0879`, a counted datum by the census the step performs); the boxes of its `place` atoms share a cell a member's body occupies (`DW0850`, which asks that of a completion volume) and the party reaches it on a proven leg (`DW0311` and its family); each item of a `holding` atom is in the party's hands in front of the step (`Flow::item_debts`, `DW0204`). A `when` with no `place` atom has no leg.
- **The exported path** carries a `when` step: the cell to stand on, where there is one, with the box its places share; the items to hold, and the one a clause reads in the main hand; the census rows its `story` terms need. The harness walks, holds and waits; it performs no game logic. The format number of `critical-path.json` moves by one.
- **Its title** says the act its condition's atoms are, read by `DW1045`'s one lexicon: a `place` atom is `reach`, a `holding` atom `take`. A `when` whose every atom is a `story` atom performs no act of the party's, so its title and its hint are read against nothing and counted, never refused.

### 5.3 A kind of trigger: `on: when` **[authored]**

`{ "on": "when", "condition": "condition/<id>" }` fires when its condition turns true while the trigger is armed, and, with `once: false`, at every later turn to true. It watches no place: `at` on one is `DW0194`, `prop` is `DW0964`, `highlight` is `DW1016`, `release` is `DW1052`, each by the rule that already refuses that field where it binds to nothing. `DW1052`'s rule judged only the press sites, so it is widened by its own quantifier — a pressable field that binds to nothing — to `release` on every trigger no hand presses (an approach, a `when`, a shot, an item raised) and to `answers` on a `when` over a `player` condition, whose turn to true is no press.

- **Emission.** Polled on the tick and edge-latched, as a `step` is. With a `player` condition each member fires it on their own turn to true and is its presser; with a `party` condition nobody is named, and `audience: presser` or `answers` on it is `DW0427`. A condition that already holds when the trigger arms fires it then.
- **What it is to the proofs** follows from the condition's standing, and from nothing the author states:
  - *story-only, over data the walk dates*: a **consequence**. It fires by itself as soon as its terms hold, in every world, so it is forced: its bundle is credited wherever its terms and its gate hold, and its datum writes are undatable, as a forced act's are (`docs/reference/delvec/compiler/flow.md`, *Acts*).
  - *derived, with a `place` or a `holding` atom, or story-only over a counted datum*: an **ambient act** the party performs by standing there or holding that, elective or forced by the rules every ambient root already has, and performed on a path that needs it by the same step a `when` objective exports (`plan::path_triggers`). Its place and its items are proven as §5.2 proves an objective's, wherever a path performs it.
  - *opaque*: not leaned on. It is admitted, shipped and counted, and §7 says how every proof reads it. This is where content drives a story nothing rests on: a reward when a side game's score is reached, a line said when a script's state changes.
- **`body-enters` is removed.** It is the `when` trigger over one `story` atom on a counted datum (`if score {{score:state/<census>}} matches 1..`), with the same edge and the same proof, and two spellings of one trigger would be two implementations of one question. Its arm of `DW1088` goes with it. A census is written by the bodies in its box and no walk dates it (spec-0134 §1), so a condition over one comes true only where a step puts the bodies there: such a trigger is an act, elective as `body-enters` was, performed by a `when` step carrying the census row, and a census term on an act's gate is answered by the census its own step performs, as the state-gate walk reads one.

## 6. Content reads the story **[authored]**

One name kind is added to spec-0144 §4.

| Kind | Id | Expands to | Resolved through |
|---|---|---|---|
| `score` | `flag/<id>`, `state/<id>`, `condition/<id>` | a score holder and an objective, two tokens: what `if score`, `scoreboard players get` and a `scores=` argument's objective take | the holder and objective the emitter itself reads that flag, datum or condition by; one function answers both, held by an agreement test over every flag, datum and condition the gallery declares |

- The holder is the party's for a flag, a `party` datum and a `party` condition, and `@s` for a `player` datum and a `player` condition.
- In a function any of the three ids is admitted, and the read is free (spec-0144 §5.3: reading is not judged). In a condition's clause `flag/` and `state/` are admitted and `condition/` is `DW1146`: a condition over a condition would make the order of the tick part of what a campaign means.
- **A write through the name is refused by the rule that exists.** The expansion, and the stand-in `delvec validate` judges, are a store under the engine's prefix, so `scoreboard players set {{score:flag/gate-open}} 1` is `DW1150`. The story's variables change only through the story's own effects.
- A flag reads 1 once set. A function tests it with `matches 1` and never with `matches 0`, for the reason of §4.2; the creator-facing page says so in those words.
- ADR-0041 §4.2 wrote this name as `{{if:flag/gate-open}}`, a whole clause. A whole clause has one polarity and no value, so it cannot read a datum; the ADR's example is corrected in the same branch (§13).

**`delvec names`** prints one `score` row per flag, per datum and per condition, with the shape in words and where the thing is declared. It prints no objective and no holder: those are derivations.

## 7. How the proofs read a gate **[authored, under ADR-0041 §4.3 "Bounded"]**

The engine proves two kinds of thing about anything gated: that it *can* happen where the story needs it, and that it *does not* happen where the story needs it not to. A condition that is not leaned on is read at its worst for each.

- **To a proof that needs the gated thing to act**, a term that is not leaned on is shut. A producer under it credits nothing; an act under it is never performed on a path and pays no debt; an objective under it is `DW1157`. When a claim then fails, the code that already names the claim fires — `DW0201`, `DW0202`, `DW0203`, `DW0204`, `DW0858` — and its message lists each consumer that would have produced what is missing and is shut by a condition, with the condition's id and its opaque clauses.
- **To a proof that needs the gated thing not to act**, a term that is not leaned on is open. A flag it could set is possibly set to every rule that reads a flag as unset; a datum it writes is undatable (`DW0879`'s rule for a write no order dates); a change to the world it makes is one a beat the party can skip makes (`DW0546`, and the shut model's worst case); a body it brings is possibly present and a stack it gives possibly held; a harm it gates is live to every protection code.

**The structure that holds this** is in the gate's type, so that no proof can read a gate without choosing. `Gate`'s fields become private, the gate fields of the objects that carry one become private to the `dsl` crate, and a gate is read through one of three views: `written()`, the four fields as the document has them, for emission, for validity (`DW0847`, the reference checks, the ledgers) and for nothing that judges attainment; `to_act(conditions)`, the lowered flags and comparisons, shut on any term that is not leaned on; `to_abstain(conditions)`, the same with every such term absent. Measured at `32339a909`: 50 calls of `gate()` or `gate_view()` in 22 files, and 123 lines in 41 files under `crates/delvec/src` that read `.requires_flags`; numbers to verify. The round that moves them (§14, round 1) states the count that took each view.

A campaign with no `conditions[]` builds the tree it built before, byte for byte: the views of a gate with no condition term are its three fields.

## 8. What is refused, and what is not

- **Refused as validity**: a clause that is not one test of the pinned game, at the pinned level, over ids the game or the campaign holds; a `party` condition that reads what it does not have; a flag read as a number other than 1.
- **Refused as a claim**: an objective that waits on, or is gated on, a condition the engine cannot lean on; a declared condition nothing reads (`DW1156`: no gate requires it, no `when` names it, no function reads it by name — a declared thing that does nothing has not worked, ADR-0041 §4.8).
- **Never refused**: an opaque condition on a trigger, an effect, a dialogue option, a cast placement, a shop offer, a trap, a loop, a lethal volume or a pulse. Nothing the engine cannot read is a reason to refuse its use; it is a reason not to rest a proof on it.
- **Not judged at all**: whether a condition a script drives is fair, fun or likely. That is the designer's.

Spec-0144's refusals stand unchanged. This step lifts none of them: an authored function still writes nothing but a store of its own, and that is exactly the write a condition reads. A function sets a score; a condition tests it; the story's own effects, gated or triggered by the condition, do everything else. No authored line writes a fact of the proof model in this step, so the proof model gains no second source of writes; what it gains is a gate term whose truth it either derives or bounds.

## 9. The codes

New, each asserted by a test and by a probe (§11):

| Code | Tier | Refuses | Quantifier | Kind (ADR-0041 §4.8) |
|---|---|---|---|---|
| `DW1153` | validation | a condition declared wrongly: an id malformed or repeated, an empty `test` | every `conditions[]` entry | validity |
| `DW1154` | validation | a clause that is not one test: two clauses, a modifier, a `run`, `if function` or `unless function` | every clause of every condition | validity |
| `DW1155` | validation | a `party` condition that reads an executor or a position (§2) | every clause of every `party` condition | validity |
| `DW1156` | validation | a declared condition nothing reads | every `conditions[]` entry | claim (declared and inert) |
| `DW1157` | validation | an objective that rests on a condition the engine cannot lean on: a `when` whose condition is opaque, or any objective whose gate requires a condition that is not story-only | every objective | story completability |
| `DW1158` | validation | a flag read by a range other than `matches 1` | every `story` atom on a flag, in a condition | validity |

Widened, each keeping its number, its tier and its kind:

| Code | Gains |
|---|---|
| `DW1146`, `DW1147`, `DW1148` (validity) | a condition's clause as a door, at its document pointer; the name kind `score`; `condition/` under `score` inside a clause |
| `DW1150` (the engine's own output) | a write through a `score` name |
| `DW0112` (validity) | a condition reference that names nothing: `requires_conditions`, a `when` objective, a `when` trigger |
| `DW0503` (validity) | a `player` condition required where no acting player is; a `player` datum read by a `party` condition |
| `DW0847` (validity) | a condition's own `story` terms, and the lowered terms of a gate with the gate's own |
| `DW0501`, `DW0502` (claim, declared and inert) | a `story` atom is a read of its datum |
| `DW0495` (the engine's own output; the author's where the clause is) | a clause reading an objective no line creates |
| `DW0984` (validity) | the condition tick |
| `DW0194`, `DW0964`, `DW1016`, `DW1052`, `DW0427` (validity) | the fields a `when` trigger does not take |
| `DW0201`, `DW0202`, `DW0203`, `DW0204`, `DW0858`, `DW0879` (story completability) | the lowered terms of a leaned-on condition; a consumer shut by a condition that is not, named as the cause |
| `DW0311` and its family, `DW0850` (story completability) | the place of a `when` objective and of a performed `when` trigger |
| `DW0546`, the shut model's codes (story completability) and the twelve protection codes (protection) | a consumer under a condition that is not leaned on, read as open |

No craft code is added: nothing here judges how a campaign looks, reads or is tuned.

## 10. The ledger

`delvec validate` and `delvec build` print `condition binding: C condition(s) — P party, Q player; A atom(s): s story, p place, h holding, o opaque; standing: k story-only, d derived, u opaque; G gate term(s) at N of 13 gate sites, W when objective(s), T when trigger(s) (c consequence, a act, f free), R read(s) by name from content; leaned on at L site(s), read at worst at M; tick: X line(s); atom table: a/b clause ends read`, zeroes included, and the build writes `validation/conditions.json` with the same counts and a row per condition: its id, subject, each clause with its atom's reading and the table row that gave it, its standing, every site that reads it with whether that site leans on it, and the SHA-256 of the canonical form of the row. A campaign that declares no condition prints the line with zeroes.

## 11. The gallery, the names, the pages

**The gallery** **[authored, under spec-0039]**. `delvec schema --stage all` exports the new surface from the types — `conditions[]`, `requires_conditions` at each gate site, the `when` objective, the `when` trigger — and the stage `content` gains one enumeration beside its two: the readings (`story`, `place`, `holding`, `opaque`), with `score` joining its name kinds. The gallery primary binds: a `party` and a `player` condition; an atom of each reading; a `story` atom on a flag, on a datum and on a counted datum; a condition of each standing; `requires_conditions` at a site of each of the ten consumer classes; a `when` objective with a place and a held item, and one of `story` atoms alone; a `when` trigger that is a consequence, one that is an act and one that is free, the free one on the score the gallery's own function keeps; a function that reads a flag, a datum and a condition by `score`. Each is accepted by perturbing it and checking an emitted byte moves; the opaque trigger's is the condition tick's line.

Refusal probes, each the primary plus one declared edit: `a-condition-with-no-test` (`DW1153`), `a-clause-that-runs-a-command` and `a-clause-that-calls-a-function` (`DW1154`), `a-party-condition-that-reads-itself` (`DW1155`), `a-condition-nothing-reads` (`DW1156`), `a-task-waiting-on-a-score-of-the-contents` and `a-task-gated-on-a-place` (`DW1157`), `a-flag-read-as-zero` (`DW1158`), `a-clause-the-game-does-not-parse` (`DW1147`), `a-condition-on-a-block-the-game-lacks` (`DW1148`), `a-condition-over-a-condition` (`DW1146`), `a-write-through-a-story-name` (`DW1150`), `a-gate-on-a-condition-nobody-declared` (`DW0112`), `a-members-condition-on-the-partys-gate` (`DW0503`), `a-condition-that-contradicts-its-gate` (`DW0847`), `a-when-trigger-with-a-place` (`DW0194`), `a-flag-only-a-free-trigger-sets` (`DW0203`), `a-way-only-a-free-trigger-opens` (`DW0548`: the gallery's way is a piece's `open-way`, and a way opened only from a root the party can skip is that rule's; `DW0546` judges footing a skippable fill lays, which round 4's test asserts), `a-when-in-a-box-nobody-stands-in` (`DW0850`).

**The pages.** `docs/reference/compiler.md` gains the stage-5 rows `conditions[]`, `requires_conditions`, the objective `when` and the trigger `on: when`, loses the `body-enters` row, and gains the condition tick's emission row, `validation/conditions.json` and the binding line; each new code has its row on the page of the module that declares it. `docs/reference/authored-content.md` gains the creator-facing section — what a condition is, the three readings and their forms, what is refused and the repair, that a script's own score is false until written — and, as its record half, the atom table with each row's read site. `docs/reference/delvec/compiler/flow.md` and `docs/reference/dsl/state.md` state the three views and the two-sided reading. `docs/reference/tools.md` gains the `score` rows of `delvec names`. The `/new-delve` page gains, in its content step, two mandatory moves: declare a condition for everything a script hands the story, and take every name in a clause from `delvec names`; and one rule of thumb the agent applies by itself: what the story must be able to finish rests on flags, data, places and held things, and a script's own score drives only what the story can do without. Nothing about a condition is a question to a person.

## 12. What is read, what is unsupported, and who owes it

Read, with the site: the twelve kinds and the clause ends of `execute if` (`commands-1.21.11.json`); that an unwritten score is false to `if` and true to `unless` (`seeding.md`, measured); the loot condition types (`registries-1.21.11.json`); the two-line form of a derived score, the volume selector and the cutscene's spectator (`compiler.md` records); the handler each `execute if` kind runs (`docs/reference/authored-content.md`, the command write table's rows `execute if …`: `checkScore`, `checkCustomPredicate`, `countItems`, `checkRegions`, `checkMatchingData`, `isChunkLoaded`, `checkStopwatch` and the lambdas of `addConditionals`).

Unsupported, each owed by a named round before the row or rule it carries is entered as measured, with its read site in the pinned jar or a run on the pinned server recorded in `docs/reference/authored-content.md`:

- **U1** every reading in §4.1 entered as anything but opaque: that the read form means what its row says, for both polarities. Read by round 2 from the pinned jar (`docs/reference/authored-content.md`).
- **U2** the forms whose answer depends on the executor or the position (§2). Read by round 2 from the pinned jar (`docs/reference/authored-content.md`).
- **U3** that `execute store success` leaves its target unwritten when an earlier clause of the chain fails. Nothing rests on it: the two-line form is correct either way. Owed by nobody, and stands named.
- **U4** what `if items entity` answers when its selector matches several entities. Read by round 2 from the pinned jar (`docs/reference/authored-content.md`): any one of them holding a matching stack, so the `holding` row reads `@a`.
- **U5** what executor and position the tick's function has. Nothing rests on it: a `party` condition is refused the forms that would read either.

## 13. What it changes in ADR-0041, and what it does not prove

- **Corrected in ADR-0041, same branch**: the name that reads a flag is `{{score:flag/…}}`, a holder and an objective, where §4.2 wrote `{{if:flag/…}}`.
- **Narrower than ADR-0041 §4.4, as a debt**: the block atom and a body the engine does not own are opaque here (§4.4); a `place` or `holding` atom is leaned on in a `when` and not in a gate (§5.1).
- **Not proven, and said so**: that an opaque condition ever comes true; that a script changes its score when its author thinks it does; that a condition a camera could satisfy stays false outside a cutscene the engine did not start; that two members can satisfy one `party` condition together where one cannot (the place atoms of one condition are proven for one body); that a row of the atom table is right about the game before U1 is paid.
- **Removed**: the trigger kind `body-enters`. Nothing owes compatibility to it.
- **Not a loosening**: no check is weakened. A proof that read three gate fields reads the same three through a view, and a gate with a condition term is, to each proof, no more open than its worst reading.

## 14. The implementation cut

One feature branch, `feature/conditions`; each round keeps its own branch and enters by a local merge. Rounds 1, 2 and 3 share no file and run together. Round 4 needs all three. Round 5 needs round 4, round 6 needs round 5, round 7 is last.

1. **The gate behind its views.** No change of format. `Gate`'s fields private, the carrying objects' gate fields private to `dsl`, the three views of §7 with a conditions argument that is empty everywhere, every reader in `delvec` moved to one view. Proof: the gallery's whole build is byte-identical before and after; the count of readers per view in the commit body; `gate_consumers.rs` unchanged and green.
2. **The atom table and the reading.** `condition-atoms-1.21.11.tsv`, its test over the pinned tree, the pure reading of a parsed clause (atom, form, polarity), the forms of §2 a `party` condition may not hold, and U1, U2 and U4 read from the pinned jar into `docs/reference/authored-content.md`. No surface. Proof: the table test with its counts; a generated corpus of clauses, each of the 21 clause ends in both polarities, read as the table says; a planted row that names no path is red.
3. **The `score` name, for a flag and a datum.** The kind, its stand-in under the engine's prefix, its rows in `delvec names`, the agreement test with the emitter. Proof: a gallery function reads a flag and a datum by name and ships with no `{{`; a write through the name is `DW1150` at `delvec validate`.
4. **A condition ships.** `conditions[]` and `requires_conditions` at `dsl_version` 0.91.0 at every gate site; `DW1153` to `DW1156` and `DW1158`; the widened validity codes; the condition tick, its seed and its guard term; `{{score:condition/…}}`; the lowering that feeds the views; the gate arm of `DW1157`; the two-sided reading of §7 with the cause named in the completability messages; the ledger and the binding line. Proof: each new code raised at its pointer and silent on the repaired document; a flag only a shut producer sets is `DW0203` naming the condition; a way only a consumer read as open lays is `DW0546`; a campaign with no condition is byte-identical.
5. **The `when` objective.** The objective kind, its emission, the proof of its place, its items and its terms at its step, the `when` step of the exported path and the harness's performance of it, the `when` arm of `DW1157`. Proof: each of the three attainments red on its own perturbation (a box with no standable cell, an item nothing supplies, a datum the path has cleared) and green on the repair; the generated PackTest completes the objective.
6. **The `when` trigger.** The trigger kind and its edge, its three standings in the flow model, the path's performance of an act, the removal of `body-enters` with the gallery's uses rewritten. Proof: a consequence's flag is credited in every world and an opaque trigger's in none; the gallery's census trigger fires as before under its new spelling, on the PackTest ladder.
7. **The gallery and the pages.** The schema export, the units bound, the nineteen probes, the reference pages, the skill page. Proof: `check-gallery-coverage.py`, `check-dw-codes.py`, `check-diagnostic-messages.py`, `check-skill-page.py` and `check-reference-versions.py` green; the gallery's binding line in the commit body.

## Acceptance criteria

Checked against `32339a909`: none holds there, and each is what implementation owes. Each states what it binds to.

1. **No condition, no change.** A campaign that declares no condition builds, at the feature's head, a tree that differs from the same campaign built at the feature's merge base (`32339a909`) only by `validation/conditions.json`, which states zero — no condition, no gate term, no row, no template skipped — and by what this spec changes in every build: the `dsl_version` each output echoes, the exported path's format number (`critical-path.json` and each `validation/world-path-*.json`), the empty `readings` enumeration and zero `score` name count of `validation/content.json`, and the manifest's hashes of those files and of the inputs, and its code list's six new codes; and it prints the `condition binding:` line with zeroes. Binds to every campaign among the engine's fixtures (`crates/dsl/fixtures/valid/*`, `crates/delvec/tests/fixtures/*`) whose documents differ between the two revisions by `dsl_version` alone and which builds at the merge base over the pinned test library, the count printed beside the fixtures excluded and why; a recorded measurement, in the commit body that closes the feature. This is a loosening: the criterion as first written bound the gallery with its conditions removed against round 1's start, and the gallery's census triggers are now `when` triggers over conditions, so no gallery without a condition remains to build; the criterion no longer binds the gallery's surfaces.
2. **The gate is read through a view.** No file under `crates/delvec/src` reads a gate field of a gate-carrying object or of `Gate`: the fields are private, so the criterion is the build. A test prints the readers of each view with their count, none of the three zero. `gate_consumers.rs` asserts that every schema object declaring `requires_flags` declares `requires_conditions`, and prints its site count.
3. **The table is held to the tree.** The test of §4.1 prints the clause ends it enumerated under `execute if` from `commands-1.21.11.json`, the number a row reads and the number opaque, the first equal to the sum of the other two; a row naming no path is red; a row reading no clause end is red. Binds to the clause ends of the pinned tree, their count printed.
4. **A clause is one test.** For each of the twelve kinds a clause of it in the gallery or in a test document parses and is read as the table says; `if function` is `DW1154`; a clause holding `run`, a modifier, or a second clause is `DW1154`; a clause the tree does not parse is `DW1147`; an unknown block id in `if block` is `DW1148`; each at `/content/conditions/<i>/test/<j>`. Binds to twelve kinds and six refusal arms.
5. **Subject.** A `party` condition holding `@s`, a `~` coordinate, `distance=`, or `dx=` with no `x=` is `DW1155`, one arm each; the same four in a `player` condition validate. A `player` condition required by an objective's gate is `DW0503`; the same condition on a dialogue option validates.
6. **The value.** In the gallery's player tree the condition tick holds, per condition, the two lines of §3, in declaration order; `setup` seeds each; the tick is called before every other function of the tick; changing one clause of one condition moves exactly that condition's second line. A generated PackTest per gallery condition of a derived standing brings the condition about by the engine's own functions and asserts the score reads 1 within two ticks and 0 before. Binds to every gallery condition, the count printed, none of the three standings zero.
7. **The story atom is the gate's term.** A generated set of conditions, each of the forms of §4.2 over one flag and one datum, is lowered and compared with the gate terms written by hand for the same meaning, equal for every case; `unless` of a two-sided range is opaque; a flag read with `matches 0` is `DW1158`; a condition requiring `at-least 5` under a gate requiring `at-most 3` of the same datum is `DW0847`.
8. **Leaning.** For a story-only condition on a gate, every completability code of §9 answers as it answers for the same terms written in the gate's own fields, on a generated pair of documents. For a condition that is not story-only on an effect that sets a flag an objective requires, the build is `DW0203` and its message names the condition and its opaque clause; on an `open-gate` a forced leg needs, the build is the code that judges a way a skippable beat opens; on a `set-state` a forced gate reads, the datum is counted undatable in the `DW0879` binding. Binds to one perturbation per side of §7 per fact kind the gallery exercises, each named.
9. **`when`, the objective.** The schema exports the kind with exactly the fields of §5.2. The gallery's two `when` objectives complete on the PackTest ladder. An opaque condition on one is `DW1157`; a box with no standable cell is `DW0850`; an item nothing on the path supplies is `DW0204` naming the step and the item; the exported path's step carries the cell, the items and the census rows, and the harness refuses a step of a kind it does not know.
10. **`when`, the trigger.** The schema exports the kind and no longer exports `body-enters`. A consequence's flag is held in every world `validation/` lists; an opaque trigger's flag in none; a path that needs an act performs it with a `when` step. `at`, `prop`, `highlight`, `release` on one, and `audience: presser` on a `party` one, are refused with the codes of §5.3.
11. **Names.** `delvec names gallery --json` lists a `score` row for every flag, datum and condition the gallery declares; the agreement test holds the name's expansion equal to the emitter's own read of each; the gallery's player tree holds no `{{`; a write through a `score` name is `DW1150` at `delvec validate`; `{{score:condition/…}}` inside a clause is `DW1146`.
12. **The gallery and the pages.** The units of §11 are bound in the gallery primary; the nineteen probes are refused with their codes; the pages state what §11 lists; `check-dw-codes.py`, `check-diagnostic-messages.py`, `check-gallery-coverage.py`, `check-skill-page.py` and `check-reference-versions.py` are green.
13. **The debts are paid or stand named.** `docs/reference/authored-content.md` holds, for U1, U2 and U4, the read site or the run that settled each, and for every row of the atom table entered as anything but opaque, its read site; a row with none is opaque in the shipped table.

## Measurements this spec states

Written into the commit bodies that land the implementation: the count of gate readers per view; the atom table's counts and the clause-end count re-measured by the test; the gallery's `condition binding` line; the lines the condition tick adds per tick and the gallery's chain length before and after.
