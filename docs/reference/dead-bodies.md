# What a command does to a player on the death screen

What the pinned game does with a command aimed at a player who has died and not yet pressed *Respawn*, and what the body that player comes back in still carries. Reader: the engine work that decides whether a bundle runs on the death edge, on the return edge, or once every member is back (`{"on":"wipe"}`). Established once against the pinned jar and treated as constant.

## Measured on a running server

`tools/maintenance/probe-dead-body.py` on the server jar `versions.toml [minecraft].server_jar_url`, sha256 `f83b8e093865806f931c7e34aae41b177d4c076335263dd124c75d6d65dd1726` (the pin), vanilla, a flat world, `keep_inventory true` as every delve sets it. A bot that keeps its death screen is killed; each command is run on the corpse and read back; the bot respawns and the new body is read. Three deaths, every repeat identical. The same seven commands run first on the living body, where each one shows, are the control.

| command on the corpse | reads back on the corpse | on the respawned body |
|---|---|---|
| `tp` to a mark | yes | **lost**: the body stands at its respawn point |
| `effect give` | yes | **lost** |
| `attribute … base set` | yes | kept |
| `gamemode spectator` | yes | kept |
| `give` (with `keep_inventory`) | yes | kept |
| `tag … add` | yes | kept |
| `scoreboard players set` | yes | kept |

`@a` and `@p` match the corpse; `@e[type=player]` does not.

## What follows (authored)

- Every one of these commands answers success on a corpse, so a bundle that runs while a member is on the death screen reports nothing wrong. Its writes to the member's place and status effects act on a body about to be replaced, and are gone when the member comes back; its writes to scores, tags, the pack, the mode and base attributes stay.
- A bundle that places the party, or gives it an effect, therefore runs after the last fallen member has come back. That is when a `wipe` trigger fires.
- `@a` reaching the corpse is why a party-addressed line is safe to run while members are down only when it writes state that survives.
