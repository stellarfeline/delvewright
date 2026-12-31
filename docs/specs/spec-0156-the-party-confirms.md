# spec-0156: A question everybody present answers before an act takes hold

- **Status**: Proposed
- **Ground**: written against `dsl 0.95.0` and `critical-path.json` format 25, read for: the acts a player makes that carry effects or complete something (`crates/dsl/src/dialogue.rs`, `quest/objective.rs`, `trigger.rs`, `economy.rs`), `compiler::emit::dialogue`, `emit::economy`, `emit::trigger`, `emit::functions` (the objective polls), `emit::grant::owed_players`, `emit::respawn`, `compiler::play`, `compiler::trial::pack`, `harness/src/party.ts`.
- **What it is for**: in a party any one member's click starts the feast, ends the story or drops the lid for everybody. A choice nobody can take back is asked of everybody it falls on, and a player alone is asked once more.
- **Numbers**: spec `0156`; `DW1198`, `DW1199`; `dsl_version` 0.96.0 (shared with spec-0157); critical-path format 26.
- **Non-goals**: a majority vote; a question with more than two answers; a question that carries a value; inferring which acts are weighty — the author says so, and the `/new-delve` page says which owe it.

## 1. The surface **[authored]**

Stage 5 declares the question once, and any act names it:

```json
"confirms": [
  { "id": "confirm/open-the-feast", "question": "Open the feast? Whoever is not back by then misses it.",
    "yes": "Open it", "no": "Not yet", "seconds": 60 }
]
```

```json
{ "label": "We are all here. Begin.", "confirm": "confirm/open-the-feast", "effects": [ … ] }
```

`confirm` is a field of the acts, not of a verb: a dialogue option, a shop offer, a trigger of any kind but `wipe`, and an `interact`, `reach-anchor` or `when` objective. Several acts may name one confirmation. `question`, `yes` and `no` are the campaign's words, inventoried as `confirm.<id>.question`, `.yes` and `.no`; `yes` and `no` are width-checked as every dialog button is (`DW0331`). `seconds` is 10 to 300, and 60 when absent.

A campaign that names none emits what it emitted before, byte for byte, in its datapack. The engine's own six lines join the chrome table of every language, so every delve's resource pack carries them.

## 2. Who is asked **[authored]**

Everybody present who has taken a class, whoever began the act included; everybody present, in a campaign with no class. The list is read on every tick the question is open, so:

- **Alone** the player is the whole list, and is asked once more.
- **Whoever leaves** is no longer waited for. If theirs was the last answer missing, the act happens on that tick.
- **Whoever joins or comes back** while the question is open is asked, and is waited for. A yes given before leaving still stands.
- **Whoever is down**, or waiting to respawn, is waited for and is asked when they are back on their feet. The clock runs meanwhile.
- **Whoever began it** is waited for in the same way while they are down, even after they said yes, because the act is theirs. If they leave, and others are present, the question closes with nothing done.
- **With nobody present** the question stands still, clock included.
- **A cutscene** holds the question, clock included.

## 3. What happens

- **Everybody has said yes**: the act happens once, as the act of the player who began it: `@s`, the credit and an `audience: actor` are theirs. A place or a condition that names nobody (an approach, a step for the party, a `when` of the party) names nobody here either.
- **One no** closes the question. The party is told who said it. Nothing else has happened.
- **`seconds` run out**: the question closes, the party is told, nothing else has happened.
- **The act's own condition stops holding** (its gate shuts, the objective is no longer pending, the price is no longer in the purse, the one who stood in the place has walked out of it): the question closes on that tick, the party is told, nothing is done.
- **It may be asked again.** An act a player makes by hand is asked again by making it again. An act a place or a condition makes would ask again on the next tick, so after a no or a silence it rests until the party has left the place and come back, or until its own `seconds` have passed once more.
- **One question at a time.** A second act made while one is open does nothing, and whoever made it is told that another question is being answered first. Making the same act again shows its question again to whoever makes it. An act that is made on every tick, an item held in use, shows it again only once it has rested for two seconds.
- **A line of an earlier question** that is clicked after that question closed says so and answers nothing, unless the same act is asking again, whose answer it then is.

## 4. How it is asked **[cited: the pinned game's dialog, `trigger` and `actionbar`; measured in `docs/reference/click-attribution.md`]**

A dialog of the pinned game takes the whole screen and frees the pointer from the view: shown to somebody in a fight it takes their controls. A clickable line of chat takes nothing until its reader opens the chat. So:

- **everybody asked** gets one line of chat: who began it, the question, and the two answers to click; a sound (`minecraft:block.note_block.chime`); and a line above the hotbar that says how to answer, with the player's own chat key (`key.chat`), repainted every second until they have answered;
- **whoever has answered** sees there instead the names still waited for;
- **whoever began the act from a screen** (a dialogue, a shop) has that screen still open, so the question takes its place as a dialog. Closing it is no answer: the chat line and the line above the hotbar stand.

Both forms run the one command, `/trigger dw.cf set <n>`: for act `n`, counted in document order over dialogue options, offers, triggers and objectives, `2n` is yes and `2n + 1` is no. Every question takes a serial that is never given twice, reloads included, and an answer is kept with the serial it was given to.

## 5. The proofs

- **The path** (format 26): `critical-path.json` gains `confirms`, one row per act that asks: `{id, act, yes, no, says, steps, ticks}`. `yes` and `no` are the commands a click on each answer runs, `steps` the steps of this path that make the act, `ticks` how long the question stands, and `says` is `yes` for an act the path's story carries out and `no` for one it never does, so a question met by the way is refused as that story refuses it. The bot, and every member of its party, answers each question it is asked with its row's command; a step that makes the act passes only when the bot was asked for it.
- **A play answers**: the input `{"do": "answer", "confirm": "confirm/…", "says": "yes" | "no"}`. A trial gives its body a class, so it is asked; the step fails when the question never came (`DW1168`). An undeclared confirmation is `DW0112`.
- **The generated tests**, four for each act, each alone on its server: `confirm_<n>_one` (alone: asked, nothing done, a yes, done once), `confirm_<n>_all` (two members and the actor: nothing until the last yes, then once, and the act is the actor's), `confirm_<n>_stop` (one no closes it with nothing done; asked again and never answered, it ends with its clock and nothing done), `confirm_<n>_left` (the one missing answer leaves, and it happens). A template of another surface that makes a confirmed act on its way answers it. An act whose gate no template can drive is skipped by name in the suite's own record.

## 6. Which acts owe one

The engine refuses nothing for want of a `confirm`: only the author knows what cannot be taken back. The `/new-delve` page states the rule: **a choice that decides an ending, closes a part of the map for good or starts what the whole party must be ready for is confirmed**.

## 7. Refusals

| code | refuses |
|---|---|
| `DW1198` | a blank `question`, `yes` or `no`; the same words for yes and no; `seconds` outside 10 to 300; a confirmation no act names |
| `DW1199` | a `confirm` on an option that also opens a `next` page; on a `wipe` trigger; on an option, an offer or a trigger with no effects |
| `DW0112` | a `confirm` that names no declared confirmation |

## 8. Acceptance criteria

1. Each rule of §7 refuses its own perturbation and passes its repair (`crates/dsl/tests/it/confirm.rs`; `gallery/probes/a-question-no-act-asks`, `gallery/probes/a-question-before-a-next-page`).
2. A campaign that names none carries no line of it in the datapack, and one that does has a single caller of what the act does, behind the last yes (`crates/delvec/tests/it/confirm.rs`).
3. Each of the four fields moves an emitted byte (same file).
4. The gallery binds every form: two dialogue options, a shop offer, a `use` and a `use-item` trigger, an `interact`, a `reach-anchor` and a `when` objective, and a play that answers.
5. The generated tests of the gallery pass on the pinned game, four per act.
6. The path names every question its steps meet, and the bot answers from it (`crates/delvec/tests/it/confirm.rs`, `harness/test/confirm.test.ts`).

## 9. Limits

- A play's `use-block` never reaches a press the engine keeps a click box over (a lever with a shut state, a chest, a door), as it does not without a question (`DW1162`), so a play cannot make and answer such an act; the path's own steps do.
- The generated tests make the acts and the answers by command. That a click on the line of chat runs the command is the pinned game's.
