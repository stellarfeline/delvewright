# `delvewright_dsl::frame`

The reference page for `crates/dsl/src/frame.rs`: the diagnostics-catalog row of every DW code this module declares. The catalog's shared rules are in [`compiler.md` §5](../compiler.md#5-diagnostics-catalog). A frame (spec-0148 §5.2) is declared here: for one function under `content/function/`, the places its computed writes of blocks reach (`within`, each a `PlaceRef` as a pulse's) and the blocks a line whose block is not literal may lay (`lays`).

## Diagnostics

### DW1172 — a frame declared wrongly (`dsl::frame`; error; exit 1)

| Code | Meaning |
|------|---------|
| `DW1172` | **A frame declared wrongly** (spec-0148 §5.2, §12), validation tier, over every `frames[]` entry: a second frame naming a function an earlier one names (at the second's `/content/frames/<i>/function`), an empty `within` (at `/content/frames/<i>/within`), a `lays` entry that is no block state of the pinned registry — an id the registry does not hold, a property it does not allow, data, a macro, or another namespace (at `/content/frames/<i>/lays/<j>`). `dsl::frame::frame_checks` raises it; the same pass refuses a region centre no bound prefab provides (`DW0142`, `DW0145`'s station kind) and an unknown `place` (`DW0112`). A place naming neither or both of `region` and `place` is `DW0929`, a function the campaign does not ship `DW1148`, and a frame that covers no clause `DW1173`, all raised by the compiler (`compiler::authored::frames`). |
