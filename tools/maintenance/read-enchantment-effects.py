#!/usr/bin/env python3
"""Read every row of `crates/delvec/data/enchantment-effects-1.21.11.tsv` against
the PINNED server jar, and write the record of each reading into
`docs/reference/authored-content.md` (spec-0144 §6 and §12, U5 for the
enchantment-effect table).

The table classes the entries of four pinned registries an authored enchantment
can carry: the effect components, the entity effects, the location-based
effects, and the attributes the `attributes` component changes. A row is entered
as measured only with its read site, so this tool states, per row:

- an effect component or an attribute: every method of the server jar whose
  bytecode loads its `EnchantmentEffectComponents` or `Attributes` field (its
  readers), named through the pinned server mappings;
- an entity or location-based effect: the class its registry's `bootstrap`
  registers under its id, and every call its `apply`, `onChangedBlock` and
  `onDeactivated` (with their lambdas) make.

What it proves, per row:

- every row names an entry of its pinned registry (`registries/data.min.json`);
- an effect row of class `none` makes none of `WRITES`, the calls that write a
  block, make, move, harm or change a body, run a function, or change what a
  player is: the calls the refused effects make;
- the `call` rows (`run_function`) call `ServerFunctionManager.execute`, and so
  does the advancement reward (`AdvancementRewards`), the reading that an
  advancement's `rewards.function` and an enchantment's `run_function` call a
  function;
- every JSON field name the engine's judgement reads is a string constant of the
  game's codec for it (`FIELDS`).

Any failure exits non-zero and writes nothing.

    tools/maintenance/read-enchantment-effects.py <server.jar> <server.txt> \
        <registries data.min.json> <work dir>            # read, and write the record
    tools/maintenance/read-enchantment-effects.py ... --check   # non-zero if the record would change

The inputs are refused on any digest but the pins `read-component-readers.py`
holds. Requires a JDK >= 21 (`JAVA_HOME`, else `javap` on PATH). A maintenance
tool: CI reads the committed table and never runs this. Run it when the MC pin
moves or a row of the table changes.
"""

from __future__ import annotations

import importlib.util
import json
import pathlib
import re
import sys
import zipfile

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
TABLE = ROOT / "crates/delvec/data/enchantment-effects-1.21.11.tsv"
RECORD = ROOT / "docs/reference/authored-content.md"
BEGIN = "<!-- read-enchantment-effects: begin -->"
END = "<!-- read-enchantment-effects: end -->"


def load(name: str, file: str):
    spec = importlib.util.spec_from_file_location(name, HERE / file)
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


RCR = load("read_component_readers", "read-component-readers.py")
RCW = load("read_command_writes", "read-command-writes.py")

ENCH = "net.minecraft.world.item.enchantment."
COMPONENTS = ENCH + "EnchantmentEffectComponents"
ATTRIBUTES = "net.minecraft.world.entity.ai.attributes.Attributes"
REGISTRY_CLASS = {
    "enchantment_entity_effect_type": ENCH + "effects.EnchantmentEntityEffect",
    "enchantment_location_based_effect_type": ENCH + "effects.EnchantmentLocationBasedEffect",
}
APPLY = ("apply", "onChangedBlock", "onDeactivated")

# The calls that make an effect write something a proof reads or the engine
# keeps: the refused effects' own calls. A `none` row makes none of them.
WRITES = {
    "Level.setBlock": "writes a block (Space)",
    "Level.setBlockAndUpdate": "writes a block (Space)",
    "ServerLevel.explode": "writes blocks and harms (Space, Harm)",
    "EntityType.spawn": "makes a body (Bodies)",
    "ServerScoreboard.addPlayerToTeam": "puts a body on a team (the engine's)",
    "LivingEntity.addEffect": "changes a body (Bodies)",
    "Entity.hurtServer": "harms a body (Harm)",
    "Entity.igniteForSeconds": "sets a body alight (Harm)",
    "Entity.push": "moves a body (Bodies)",
    "Entity.setDeltaMovement": "moves a body (Bodies)",
    "Entity.addDeltaMovement": "moves a body (Bodies)",
    "Player.causeFoodExhaustion": "changes a player's hunger (Bodies)",
    "AttributeMap.addTransientAttributeModifiers": "changes a body's attributes (Bodies)",
    "ServerFunctionManager.execute": "runs a function (call)",
}

# The JSON field names spec-0144 §3 and §6 judge, each a string constant of the
# game's codec that reads it.
FIELDS = [
    ("net.minecraft.advancements.Advancement", ["parent", "criteria", "rewards"]),
    ("net.minecraft.advancements.Criterion", ["trigger", "conditions"]),
    ("net.minecraft.advancements.AdvancementRewards", ["function", "loot", "recipes", "experience"]),
    ("net.minecraft.world.level.storage.loot.predicates.LootItemCondition", ["condition"]),
    ("net.minecraft.world.level.storage.loot.predicates.ConditionReference", ["name"]),
    (ENCH + "Enchantment", ["effects", "exclusive_set"]),
    (ENCH + "Enchantment$EnchantmentDefinition", ["supported_items", "primary_items"]),
    (ENCH + "ConditionalEffect", ["effect", "requirements"]),
    (ENCH + "TargetedConditionalEffect", ["effect", "requirements"]),
    (ENCH + "effects.AllOf", ["effects"]),
    (ENCH + "effects.RunFunction", ["function"]),
    (ENCH + "effects.EnchantmentAttributeEffect", ["attribute"]),
    ("net.minecraft.tags.TagFile", ["values"]),
    ("net.minecraft.tags.TagEntry", ["id"]),
]

# What the readers of each `none` component and attribute do, and why a proof
# reads none of it: the reading of the readers listed beside it.
MEANS = {
    "ammo_use": "the ammunition a shot uses",
    "armor_effectiveness": "how much of a victim's armour a blow ignores, in the damage arithmetic",
    "block_experience": "the experience a broken block drops (breaking is refused to an adventure-mode player)",
    "crossbow_charge_time": "a crossbow's charge time",
    "crossbow_charging_sounds": "a crossbow's charging sounds",
    "damage": "the damage a blow deals",
    "item_damage": "the durability a use costs (the proofs model no durability, as the `weapon` component)",
    "knockback": "the knockback a blow deals",
    "mob_experience": "the experience a killed mob drops",
    "projectile_count": "how many projectiles a shot fires",
    "projectile_piercing": "how many bodies a projectile passes",
    "projectile_spread": "the spread of a shot",
    "repair_with_xp": "the durability picked-up experience repairs",
    "smash_damage_per_fallen_block": "a mace's damage per block fallen",
    "trident_return_acceleration": "how fast a loyal trident returns",
    "trident_sound": "the sound a thrown trident plays",
    "post_attack": "the effects run after a blow lands; it holds entity effects, judged by theirs",
    "post_piercing_attack": "the effects run after a piercing blow; it holds entity effects, judged by theirs",
    "hit_block": "the effects run when a projectile or a blow hits a block; it holds entity effects, judged by theirs",
    "tick": "the effects run each tick the item is worn or held; it holds entity effects, judged by theirs",
    "projectile_spawned": "the effects run on a projectile when it is fired; it holds entity effects, judged by theirs",
    "location_changed": "the effects run when the wearer moves; it holds location-based effects, judged by theirs",
    "attributes": "the attribute modifiers the item applies while equipped; judged by the attribute each changes",
    "attack_damage": "the damage a blow deals",
    "attack_knockback": "the knockback a blow deals",
    "attack_speed": "how soon a blow recharges",
    "sweeping_damage_ratio": "the damage a sweep deals to the bodies beside the target",
    "luck": "the luck a loot roll and a catch read (the engine writes no `quality` or `bonus_rolls`)",
}


def fail(msg: str) -> None:
    sys.exit(f"read-enchantment-effects: {msg}")


def read_table() -> list[tuple[str, str, str, str]]:
    rows = []
    for line in TABLE.read_text(encoding="utf8").splitlines():
        if not line or line.startswith("#"):
            continue
        cols = line.split("\t")
        if len(cols) != 4:
            fail(f"{TABLE.name}: `{line}` is not four columns")
        rows.append(tuple(cols))
    return rows


def effect_classes(jar, registry: str) -> dict[str, str]:
    """{id: Mojang class} that the registry's `bootstrap` registers: each
    `ldc <id>` followed by `getstatic <class>.CODEC:MapCodec`."""
    cls = REGISTRY_CLASS[registry]
    code = jar.disassemble(jar.d2o[cls])
    pairs = re.findall(
        r"// String (\w+)\n[^\n]*// Field ([\w$]+)\.\w+:Lcom/mojang/serialization/MapCodec;", code
    )
    if not pairs:
        fail(f"no registration read from {cls}")
    return {i: jar.o2d[o] for i, o in pairs}


def applies(jar, cls: str) -> list[str]:
    """Every distinct call the effect class's apply family and their lambdas make."""
    out: set[str] = set()
    for m, (calls, _) in jar.methods(cls).items():
        if m in APPLY or any(m.startswith(f"lambda${a}$") for a in APPLY):
            out.update(calls)
    return sorted(out)


def short(cls: str) -> str:
    return cls.split(".")[-1]


def main(argv: list[str]) -> int:
    check = "--check" in argv
    args = [a for a in argv[1:] if a != "--check"]
    if len(args) != 4:
        print(__doc__, file=sys.stderr)
        return 2
    jar_path, mappings, registries, work = args
    for path, algo, want in (
        (jar_path, "sha256", RCR.SERVER_SHA256),
        (mappings, "sha1", RCR.MAPPINGS_SHA1),
        (registries, "sha256", RCR.REGISTRIES_SHA256),
    ):
        if RCR.digest(path, algo) != want:
            fail(f"{path} is not the pinned input ({algo} {want})")
    regs = json.loads(pathlib.Path(registries).read_text())
    work = pathlib.Path(work)
    work.mkdir(parents=True, exist_ok=True)
    inner = work / "server-1.21.11.jar"
    with zipfile.ZipFile(jar_path) as z:
        inner.write_bytes(z.read("META-INF/versions/1.21.11/server-1.21.11.jar"))
    jar = RCW.Jar(inner, pathlib.Path(mappings))
    mtext = pathlib.Path(mappings).read_text()

    rows = read_table()
    for reg, ident, _, holds in rows:
        bare = ident.removeprefix("minecraft:")
        if bare not in regs.get(reg, []):
            fail(f"the row `{reg} {ident}` names no entry of the pinned `{reg}`")
        if holds != "-" and holds not in regs:
            fail(f"the row `{reg} {ident}` holds `{holds}`, which is no pinned registry")

    def readers(owner: str, reg: str) -> dict[str, list[str]]:
        # The rows' own entries: a field is the id in upper case for every
        # classed one (an unclassed one may differ: `SPAWN_REINFORCEMENTS_CHANCE`).
        labels = {
            r[1].removeprefix("minecraft:").upper(): r[1].removeprefix("minecraft:")
            for r in rows
            if r[0] == reg
        }
        try:
            reads, _ = RCR.field_readers(inner, mtext, owner, labels)
        except RuntimeError as e:
            fail(str(e))
        out: dict[str, set[str]] = {}
        for label, c, meth in reads:
            if c == owner:
                continue
            out.setdefault(label, set()).add(f"{short(c)}.{meth}")
        return {k: sorted(v) for k, v in out.items()}

    comp_readers = readers(COMPONENTS, "enchantment_effect_component_type")
    attr_readers = readers(ATTRIBUTES, "attribute")
    effects = {r: effect_classes(jar, r) for r in REGISTRY_CLASS}
    for r, m in effects.items():
        if sorted(m) != sorted(regs[r]):
            fail(f"{REGISTRY_CLASS[r]} registers {sorted(m)}, the pinned `{r}` holds {sorted(regs[r])}")

    # The reading that a reward and `run_function` call a function.
    reward = sorted(
        m for m, (calls, _) in jar.methods("net.minecraft.advancements.AdvancementRewards").items()
        if "ServerFunctionManager.execute" in calls
    )
    if not reward:
        fail("AdvancementRewards calls no ServerFunctionManager.execute")

    for cls, names in FIELDS:
        consts = {s for _, (_, strs) in jar.methods(cls).items() for s in strs}
        missing = [n for n in names if n not in consts]
        if missing:
            fail(f"{cls} holds no string constant {missing}")

    lines = []
    for reg, ident, klass, holds in rows:
        bare = ident.removeprefix("minecraft:")
        if reg in REGISTRY_CLASS:
            cls = effects[reg][bare]
            calls = applies(jar, cls)
            writes = [c for c in calls if c in WRITES]
            if klass == "none" and writes:
                fail(f"`{reg} {ident}` is `none` and its class {cls} calls {writes}")
            if klass == "call" and "ServerFunctionManager.execute" not in calls:
                fail(f"`{reg} {ident}` is `call` and {cls} runs no function")
            defined = [a for a in APPLY if a in jar.methods(cls)]
            site = ", ".join(f"`{short(cls)}.{a}`" for a in defined)
            shown = [c for c in calls if not c.split(".")[0] in ("List", "Iterator", "Optional", "Math", "Mth", "Vec3", "Boolean", "Float", "Iterable")]
            if klass == "call":
                why = "runs the named function: `ServerFunctionManager.execute`"
            elif holds != "-":
                why = "calls each held effect's own: what it does is what they do"
            else:
                why = "none of the write calls"
            lines.append(f"| `{reg}` `{bare}` | `{klass}` | {site} | {', '.join(f'`{c}`' for c in shown)} | {why} |")
        else:
            found = (comp_readers if reg == "enchantment_effect_component_type" else attr_readers).get(bare, [])
            if not found:
                fail(f"`{reg} {ident}` has no reader in the pinned jar")
            lines.append(f"| `{reg}` `{bare}` | `{klass}` | readers | {', '.join(f'`{c}`' for c in found)} | {MEANS[bare]} |")

    any_named = []
    for reg in REGISTRY_CLASS:
        classed = {r[1].removeprefix("minecraft:") for r in rows if r[0] == reg}
        for bare in sorted(effects[reg]):
            if bare in classed:
                continue
            w = [WRITES[c] for c in applies(jar, effects[reg][bare]) if c in WRITES]
            any_named.append(f"`{bare}` ({reg.removeprefix('enchantment_').removesuffix('_effect_type').replace('_', '-')}): {', '.join(sorted(set(w))) or 'no write call read; `any` until its row is read'}")

    total = sum(len(regs[r]) for r in ("enchantment_effect_component_type", "enchantment_entity_effect_type", "enchantment_location_based_effect_type", "attribute"))
    body = [
        BEGIN,
        "",
        f"Read by `tools/maintenance/read-enchantment-effects.py` against the pinned server jar (sha256 `{RCR.SERVER_SHA256}`, its inner `server-1.21.11.jar`), named through the server mappings (sha1 `{RCR.MAPPINGS_SHA1}`), with `javap -p -c`, over the registries of `registries/data.min.json` (sha256 `{RCR.REGISTRIES_SHA256}`). {len(rows)} of {total} entries classed by a row; the other {total - len(rows)} are `any`. For an effect row of class `none`, its class makes none of the {len(WRITES)} write calls (`{'`, `'.join(sorted(WRITES))}`); for a component or attribute row, the readers are every method whose bytecode loads its field.",
        "",
        f"An advancement's `rewards.function` and an enchantment's `run_function` call a function: `AdvancementRewards.{', '.join(reward)}` and `RunFunction.apply` call `ServerFunctionManager.execute`. The JSON field names the engine reads are string constants of the codecs that read them: {'; '.join(f'`{short(c)}` ' + ', '.join(f'`{n}`' for n in ns) for c, ns in FIELDS)}.",
        "",
        "| Row | Class | Read site | Calls or readers | What it does |",
        "|-----|-------|-----------|------------------|--------------|",
        *lines,
        "",
        "Effects left to `any`, with the write calls their classes make: " + "; ".join(any_named) + ".",
        "",
        END,
    ]
    block = "\n".join(body)
    text = RECORD.read_text(encoding="utf8")
    if BEGIN in text:
        new = text[: text.index(BEGIN)] + block + text[text.index(END) + len(END):]
    else:
        fail(f"{RECORD.name} holds no `{BEGIN}`")
    if check:
        if new != text:
            print("read-enchantment-effects: the record would change", file=sys.stderr)
            return 1
        return 0
    RECORD.write_text(new, encoding="utf8")
    print(f"read-enchantment-effects: {len(rows)} row(s) read of {total} entries", file=sys.stderr)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
