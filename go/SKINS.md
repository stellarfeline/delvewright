# Delve resource pack

This delve ships a server resource pack (`resourcepack.zip`). It is SERVED by
the server and never installed into a player's own `resourcepacks/` folder:
a served pack applies while the player is connected and is gone when they
leave, so nothing this delve changes follows them into another world. Every
server that runs this delve serves it and sets the itzg env:

- `RESOURCE_PACK` = the URL the delve serves `resourcepack.zip` at
- `RESOURCE_PACK_SHA1` = `816478fe96470b810fb265dff4ea874f80400260`
- `RESOURCE_PACK_PROMPT` = a JSON text component (not a bare string)

This delve REQUIRES the pack (`require-resource-pack=true` in
`server/server.properties`): a player who declines the prompt is
disconnected. A host may override that with `RESOURCE_PACK_ENFORCE`.

Baked skins (`skins/<id>.png` → the pack path beside it):

- `bearer` → `assets/delvewright/textures/npc/gallery/bearer.png`
- `curator` → `assets/delvewright/textures/npc/gallery/curator.png`

Art-title font (spec-0014): `delve:art` — an original 5x7 pixel bitmap
font at `assets/delve/font/art.json` (+ `assets/delve/textures/font/art.png`),
used by `narrate` `style: art`.

Languages: this delve's in-game text ships in English plus zh-cn.
A player's own client language is used automatically; anything else
reads English. A player who DECLINES the resource-pack prompt reads
English too, and the delve is fully playable that way — the pack adds
the other languages, it is never required to finish the delve.

## Textures

Vanilla textures this delve replaces, for every player who accepts the pack
(a player who declines sees vanilla's). `textures/<id>.png` → the vanilla path:

- `hall-stone` → `assets/minecraft/textures/block/stone_bricks.png` (1×); licence `original`, source `original`; shown by every frame, the viewer and the palette; sheet: `delvec textures` writes `review/textures/hall-stone.png`
- `drowned-wrap` → `assets/minecraft/textures/entity/zombie/drowned_outer_layer.png` (1×); licence `original`, source `original`; sheet only — no frame this engine renders draws it; sheet: `delvec textures` writes `review/textures/drowned-wrap.png`
