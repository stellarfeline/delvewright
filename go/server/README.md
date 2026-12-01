# server/

Level config for campaign `gallery`. The world is generated on first server boot
from `server.properties` (no region files shipped, spec-0002):

- `level-type=minecraft:flat` + `generator-settings` with an empty layer list and
the datapack's own void biome (`minecraft:the_void`, except that it rains) ⇒ a
void world in which a declared weather falls on the play area.
- `level-seed=20260819` pins world generation (ADR-0006); v0 uses no other randomness.
- `gamemode=adventure`, `difficulty=normal`, no structures/monsters.
- `view-distance=12` / `simulation-distance=10` (chunks) are pinned here rather
than left to the host: the delve renders and ticks the same everywhere. The
view distance is the campaign's declaration (declared in `world.view_distance`); a player's client draws
the smaller of it and their own render-distance setting, so a player who
wants every far view this delve was designed with sets render distance to
at least 12 chunks.
- `resources.properties` states what this delve asks of its host: `heap-max=5G`
for 4 players at this view distance (637 chunks each). The shipped
image and the playtest server start the JVM at that ceiling unless the operator
names one.

The compiler-emitted `#minecraft:load` bootstrap (`datapack/`) places each area's
prefab with `/place template` and summons NPCs; nothing is baked into region
bytes, so byte-identity (ADR-0006) covers the whole `<out>/` tree.
