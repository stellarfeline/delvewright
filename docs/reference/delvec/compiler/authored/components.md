# `delvec::compiler::authored::components`

The reference page for `crates/delvec/src/compiler/authored/components.rs`: the diagnostics-catalog row of every DW code this module declares. The catalog's shared rules are in [`compiler.md` §5](../../../compiler.md#5-diagnostics-catalog). The surface the module judges, a stack's `components`, is the item stack row of [`compiler.md` §2](../../../compiler.md); what each row of the component table rests on is in [`authored-content.md`](../../../authored-content.md).

## Diagnostics

### DW1152 — one fact, one home (`compiler::authored::components`; error; exit 1)

| Code | Meaning |
|------|---------|
| `DW1152` | **A `components` key whose fact a typed field of the stack owns** (spec-0144 §10), validation tier: `minecraft:custom_name` (the field `name`), `minecraft:enchantments` and `minecraft:stored_enchantments` (`enchantments`), `minecraft:potion_contents` (`contents`), `minecraft:fireworks` (`fireworks`), with or without `!`. Raised at the key's pointer, naming the field to write it as. |
