# `delvec::compiler::mayhold`

The reference page for `crates/delvec/src/compiler/mayhold.rs`: **what a cell may hold** (spec-0148 §4.2, §6.2). It declares no DW code; the codes that read it are on the pages of the modules that declare them.

One account, per cell, of every block a runtime write may lay there — every effect that writes a box (`plan::effect_writes`), every write and frame the region model carries (declared, derived and a solid body's reach), every line of the campaign's own content, read or bounded, and both phases of every timed gate — enumerated once (`each_write`) and read three ways: `runtime_writes`, `runtime_clears` and `writers_of`. `possible` and `MayHold` answer, per cell, every block it may hold at once; the signal rule (`DW1047`), the sculk proofs (`DW1001`, `DW0998`, `DW0999`), the dispenser's mouth (`DW1167`) and the entry atom (`compiler::entry`, an entry's cell no source may reach) read it.

`closure_of` closes the account over what the world's blocks do by themselves — a fluid's flow, a block's fall or break, a block a member places from an item it holds, a reader's state no signal holds — and `close_dated` dates each derived cell by the writes that cause it ([`compiler.md`](../../compiler.md#what-a-block-does-by-itself)). The build prints `what a block does by itself: …`.
