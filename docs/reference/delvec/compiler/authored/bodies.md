# `delvec::compiler::authored::bodies`

The reference page for `crates/delvec/src/compiler/authored/bodies.rs`: the diagnostics-catalog row of every DW code this module declares. The catalog's shared rules are in [`compiler.md` §5](../../../compiler.md#5-diagnostics-catalog). Bodies written by a campaign's own content (spec-0148 §8) are judged here, each clause by whom its selector reaches (`authored::selector`) and when its line runs (`authored::certainty`): `make`, `put-body`, `affect-party`, `strike-here`, `turn-party` and `change-own` are read; `put-party` is not entered (`DW1149`: the `teleport` effect keeps a member under a cutscene camera and seats each member on a cell of their own, which an authored `teleport @a` does not); a body whose row changes blocks or is solid is `DW1149` until its frame enters the account of what a cell may hold. A clean, dated clause a proof reads is carried on its `run` as the story effect it is read as (`bodies::read_as`, `content::install_reads`): `give-item`, `give-effect`, `lightning`.

## Diagnostics

This module declares no code of its own. Its refusals are `DW1149` and `DW1150` (`compiler::authored`), `DW1174` (`compiler::authored::harm`) and the authored arm of `DW0731` (`admit::diag`): a body that runs commands, or a falling block that lays a block the admission audit refuses or carries `TileEntityData`.
