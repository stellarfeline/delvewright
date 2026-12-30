# `delvec::compiler::view::stage`

The reference page for `crates/delvec/src/compiler/view/stage.rs`: the diagnostics-catalog row of every DW code
this module declares. The catalog's shared rules are in [`compiler.md` §5](../../../compiler.md#5-diagnostics-catalog). The record's fields are in [`compiler.md`](../../../compiler.md), *What a picture is staged with*.

## Diagnostics

### DW1197 — a picture's stage cannot be set (`compiler::view::stage`; error; exit 3)

| Code | Meaning |
|------|---------|
| `DW1197` | **A camera's `stage` in `design/cameras.json` cannot be set as it is written.** The message names the camera, the body or the rig, and the reason. Read with the record, by `delvec build` (build tier, exit 3), `delvec cameras` and `delvec place-camera` (exit 2): a number that is not finite or is out of its range, a `tick` before the clip begins, a `hide` that reaches nothing. Asked of the campaign and of the world the camera stands in, by `delvec cameras` before any frame is drawn: a kind the renderer has no body for; a joint its model does not have (its parts are listed); an `nbt` that does not read, or that states what `entity`, `pos` or `yaw` state; an item the game does not have; a skin in neither `design/stage-skins/` nor `skins/`, or on a body that is no mannequin; a body with a full block through its middle or its head; a body with nothing under its feet that is neither `riding` nor `aloft`; a rig or clip the library does not hold, or a `tick` past the end of a clip that does not loop; an `atmosphere` the campaign does not declare; and `atmosphere`, `clouds` or `fog` under rain or thunder, which the renderer does not draw. There is no override: a body meant to hang in the air states `aloft`. Proven by the module's tests, one edit per reason. |
