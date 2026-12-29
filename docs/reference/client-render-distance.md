# How far the client draws

For the agent who maintains the sky and the haze of the engine's frames (`crates/delvec/src/compiler/view/`). It answers three questions: how far the pinned client can be set to draw, how far a new client draws, and what the sky takes from it.

Every rule is **cited**: read from the pinned client. Mojang's code is not redistributable: this page names classes and methods and states their values. It copies no code.

## Instrument

- Client jar: piston-meta `downloads.client` for 1.21.11, sha1 `ba2df812c2d12e0219c489c4cd9a5e1f0760f5bd`.
- Mappings: piston-meta `downloads.client_mappings` for 1.21.11, sha1 `031a68bebf55d824f66d6573d8c752f0e1bf232a`.
- Method: `javap -p -c` (OpenJDK 17) on the classes of the jar as they ship, each name looked up in the mappings. The callers of a method are found by reading the constant pool of all 10,291 classes of the jar.
- Cross-check (second method): the `options.txt` a 1.21.11 client wrote (`version:4671`) holds `graphicsPreset:"fancy"` and `renderDistance:16`.

## What was read

| Question | Answer | Read site |
|---|---|---|
| The range of the option | 2 to 32 chunks; 2 to 16 when the Java heap's maximum is under 1,000,000,000 bytes | `Options.<init>`, the `options.renderDistance` option |
| The option's own default | 12 chunks | the same |
| The default graphics preset | `FANCY` | `Options.<init>`, the `options.graphics.preset` option |
| When a preset is applied | at every start, with the preset the options hold; and when the player picks one | `Minecraft.<init>` calls `Options.applyGraphicsPreset` |
| What a preset sets | `FAST` 8 chunks, `FANCY` 16, `FABULOUS` 32; `CUSTOM` sets nothing | `GraphicsPreset.apply` |
| Where there is no `options.txt` | nothing is loaded, so the default preset stands | `Options.load` |
| What a server changes | the client draws the smaller of its option and the distance the server sends | `Options.getEffectiveRenderDistance` |

**A new client therefore draws 16 chunks, not 12.** The option's 12 is overwritten by the `FANCY` preset before the first frame. 12 is only what the option holds before that.

## What the engine takes from it

- `scene::CLIENT_RENDER_DISTANCE_MAX` is the 32 of the option's range. No frame stands under the haze of a farther client.
- `scene::CLIENT_RENDER_DISTANCE` is the option's own 12. It is the least distance a frame's haze stands for, and the distance of a path-traced picture's sky where its `stage` states an `atmosphere`.
