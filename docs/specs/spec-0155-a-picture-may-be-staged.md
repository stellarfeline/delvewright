# spec-0155: A picture may be staged — a camera's record places bodies for that one picture, holds them in a stated moment, leaves bodies of the world out, names the air the picture is taken in, and answers no approved image where the campaign has none

- **Status**: Proposed
- **Depends on**: spec-0070 (the camera record), spec-0079 (a camera's sky), spec-0089 (the moment a camera stands in), spec-0122 §7.2 (a camera without an approved image), spec-0112 (the one renderer).
- **What it is for**: a delve's pictures show people sitting at a table, a player with a sword before the creature, a barrel halfway up a hill. A written world holds none of these: a saved body has no stride and no raised arm, a player is not in it, and an assembly stands at its rest pose. A creator states the picture instead, beside its camera.
- **Numbers**: spec `0155`, `DW1197`.
- **Non-goals**: moving pictures; any change to a campaign, its world or its proofs; a pose for a review frame, which shows what the build made.

## 1. The stage belongs to the picture

`cameras[].stage` in `design/cameras.json` is optional, and so is each of its fields. It emits nothing and no proof reads it. Only `delvec cameras` draws it; review frames, panoramas and the build's own shots never do. The frame's manifest carries the stage whole, and the run prints one line per staged picture. A camera that is moved keeps its stage.

## 2. What it states

- **`bodies`**: a kind, its feet and its yaw; the rest of the body in the game's own words (`nbt`); a mannequin's `skin`; and the moment it is caught in, which no save holds: a stride, a swing, an item in use, anger, dying, sitting, or parts of its model turned by hand (`joints`). A block or item display is a body too, all in the game's own words: a creature a campaign builds of displays and moves by its functions is no rig, and a picture holds it as its parts.
- **`assemblies`**: a rig of the library at a tick of a clip, held between two frames as the client draws it on the way.
- **`hide`**: the world's bodies left out, by place, reach and kind.
- **`atmosphere`**, **`clouds`**, **`fog`**: the air. An atmosphere is the campaign's or the game's, and the renderer reads its biome at the frame's clock. In a path-traced picture its sky is that of a client drawing 12 chunks, however far the picture shows.
- **`candle_flames`**: the flame the client draws as a particle over a lit candle.
- **`lamp_face`**: how bright the lens sees a lamp's own face, apart from the light it casts. The exposure stays the engine's (`DW1010`): this changes no light in the room.

A skin that only pictures wear lives in `design/stage-skins/`, which no build ships. A picture never wears a real player's skin.

## 3. What is refused

One code, `DW1197`, with the reason in its words; the list is in `docs/reference/delvec/compiler/view/stage.md`. A number out of its range is refused by the record's one reader. What only the camera's world can answer — a body in a wall, one on air, a rig, a joint, a skin — is refused by `delvec cameras` before it draws a frame, every reason at once. Nothing is refused for taste: whether a pose is natural is looked at.

A frame that draws the missing texture or the missing model anywhere is a picture that lacks something, and `DW1100` refuses the delivered picture and names what was missing.

## 4. A campaign with no approved image states its cameras by note

The approved images are optional, and a campaign that took none carries no `design.json`. Its cameras state no `answers`: each names what it frames in `note` and states its own `sky`, as a test level's do. A row that states `answers` there names an image that does not exist, and is refused.

**This is a loosening of `DW0721`.** Spec-0070 and spec-0122 §7.2 refuse a camera with no `answers` on every campaign that is not a test level. It is now refused only where the campaign carries `design.json`; there the rule is as strict as before, and so is `DW0900`. What is no longer refused: a campaign that is no test level, carries no `design.json` and has a camera with no `answers`. The count is printed on every run (`answers: … ; N camera(s) answer no approved image …`), and the staging gate still refuses a design record that was lost (`design/README.md` names an approved set and `design.json` is absent).

## 5. The renderer

The stage is drawn by Lumenwright's own surface: bodies placed for one frame, a test for the bodies left out, a stated biome, clouds, fog, candle flames and an emitter's face. The version that carries them is pinned in `crates/delvec/Cargo.toml`.

## Acceptance criteria

1. A body stated with every field reaches the renderer with each of them, and a rig between two frames is held between them (`view::stage` tests).
2. Each reason of `DW1197` is met by one edit of a stage that is set, and refused in its own words (`view::stage` tests).
3. The gallery holds a staged camera that binds every unit of the stage's schema, and `delvec cameras` draws it.
4. Two builds of one campaign, with and without a camera's `stage`, write the same `datapack/`, `server/` and `resourcepack.zip`, byte for byte.
5. A record without a `stage` is read, written and drawn as before.
6. A camera with no `answers` builds and is drawn on a campaign with no `design.json`, a test level or not; beside a `design.json` the build and `delvec cameras` refuse it `DW0721`, naming the camera; a camera that answers an image where there is no `design.json` is refused (`a_camera_answers_no_row_only_where_there_is_no_design_record`).
7. After a step whose beat applies a world-edits batch, the camera's world holds the batch's blocks, cell for cell the world the build writes for that step (`a_camera_after_an_edit_that_waits_sees_it_laid`).
