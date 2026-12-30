# spec-0157: A respawn wait has a gate

- **Status**: Proposed
- **Ground**: written against `dsl 0.95.0`, read for: `world.respawn_wait` (spec-0077) in `crates/dsl/src/world.rs`, `emit::respawn`, `lethal_volumes[].when` and the one `Guard`.
- **What it is for**: a wait is right for a hard fight and wrong for a stroll through a town. One world has both.
- **Numbers**: spec `0157`; no new code; `dsl_version` 0.96.0 (shared with spec-0156).
- **Non-goals**: two waits of two lengths; a wait per region.

## 1. The surface **[authored]**

`respawn_wait` takes `when`, the gate `lethal_volumes[].when` takes: `requires_flags`, `forbids_flags`, `requires_state` and `requires_conditions`.

```json
"respawn_wait": { "seconds": 20, "when": { "requires_flags": ["flag/siege-begun"], "forbids_flags": ["flag/siege-over"] } }
```

Absent, the wait always holds, and the datapack is byte for byte what it was. The gate is read of the party, so a datum of one player's is refused in it (`DW0503`), as is a term nothing declares.

## 2. When it is read

Once, on the tick the player comes back, before anything else of the wait. Shut, the player is put on their checkpoint at once, as in a campaign with no wait.

**A gate that turns while somebody waits changes nothing for them.** Whoever is waiting waits out their own clock, and a gate that opens puts nobody who is already back into a wait. A wait shortened by a story beat the waiting player did not see would read as a fault, and one begun late would take a player out of a fight they are in.

A wipe ends every wait as before, whatever the gate reads.

## 3. Acceptance criteria

1. Absent, the emitted tree is unchanged; present, `rw_begin` alone gains the gate's terms (`crates/delvec/tests/it/respawn_wait.rs::a_gated_wait_reads_its_gate_once_on_the_way_back`).
2. The gate is one of the sites the one guard enumeration walks, so an undeclared term is refused at its own pointer (`crates/dsl/tests/it/confirm.rs`, `gate_consumers.rs`).
3. The gallery's wait carries a gate.
