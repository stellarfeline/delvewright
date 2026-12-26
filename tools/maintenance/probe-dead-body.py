#!/usr/bin/env python3
"""Measure, on the PINNED server, what a command does to a player on the death
screen, and what of it the respawned body still carries.

`{"on":"wipe"}` fires only once every fallen member has come back. This tool asks
the running game why that wait is owed: it kills a mineflayer bot that does not
dismiss its death screen, runs against the corpse each kind of command a
trigger's bundle emits, reads the corpse back, lets the bot respawn, and reads
the body it gets. The same commands are then run on the living body as the
control: a command that changes nothing there measured nothing (exit 2).

    tools/maintenance/probe-dead-body.py --jar SERVER_JAR --work DIR \
        --node-modules DIR [--java JAVA] [--node NODE] [--repeats N]

`--node-modules` is a `node_modules` directory carrying mineflayer at the
version `harness/package.json` pins. The jar is refused unless its sha256 is the
`versions.toml` pin. Requires a JDK >= 21 and free local ports 25995/25996;
`--work` must not exist. The findings are `docs/reference/dead-bodies.md`.
Maintenance tool: CI never runs this. Exit 0 when the game agrees with `EXPECT`,
1 when it disagrees, 2 when the control shows nothing was measured.
"""

from __future__ import annotations

import argparse
import hashlib
import importlib.util
import os
import pathlib
import queue
import shutil
import subprocess
import sys
import threading
import time

HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent / "lib"))
from versions import pin as versions_pin  # noqa: E402

# The rcon client, and its rule that every reply is read, are the click probe's.
_spec = importlib.util.spec_from_file_location("click_probe", HERE / "probe-click-attribution.py")
assert _spec is not None and _spec.loader is not None
click = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(click)

BOT = "Probe"
Y = click.STAND_Y
DEATH, SPAWN, MARK = (4, 4), (2, 2), (12, 12)

# act -> (command, the reply it must start with, read of what it changed).
ACTS: dict[str, tuple[str, str, str]] = {
    "teleport": (f"tp {BOT} {MARK[0]}.5 {Y} {MARK[1]}.5", "Teleported ",
                 f"execute if entity @a[name={BOT},x={MARK[0]},y={Y},z={MARK[1]},dx=0,dy=1,dz=0]"),
    "effect": (f"effect give {BOT} minecraft:speed 600 1", "Applied effect ",
               f"execute if data entity {BOT} active_effects[{{id:\"minecraft:speed\"}}]"),
    "attribute": (f"attribute {BOT} minecraft:scale base set 0.5", "The base value ",
                  f"execute if data entity {BOT} attributes[{{id:\"minecraft:scale\",base:0.5d}}]"),
    "gamemode": (f"gamemode spectator {BOT}", "Set ",
                 f"execute if entity @a[name={BOT},gamemode=spectator]"),
    "give": (f"give {BOT} minecraft:stick 1", "Gave ",
             f"execute if data entity {BOT} Inventory[{{id:\"minecraft:stick\"}}]"),
    "tag": (f"tag {BOT} add probe_tag", "Added tag ",
            f"execute if entity @a[name={BOT},tag=probe_tag]"),
    "score": (f"scoreboard players set {BOT} probe 1", "Set ",
              f"execute if score {BOT} probe matches 1"),
}
UNDO = {
    "teleport": f"tp {BOT} {SPAWN[0]}.5 {Y} {SPAWN[1]}.5",
    "effect": f"effect clear {BOT}",
    "attribute": f"attribute {BOT} minecraft:scale base reset",
    "gamemode": f"gamemode adventure {BOT}",
    "give": f"clear {BOT} minecraft:stick",
    "tag": f"tag {BOT} remove probe_tag",
    "score": f"scoreboard players reset {BOT} probe",
}
# act -> (the corpse shows it, the respawned body keeps it). Written down after
# it was measured; the tool exits 1 when the game disagrees.
EXPECT: dict[str, tuple[bool, bool]] = {
    "teleport": (True, False),
    "effect": (True, False),
    "attribute": (True, True),
    "gamemode": (True, True),
    "give": (True, True),
    "tag": (True, True),
    "score": (True, True),
}


class Bot:
    def __init__(self, node: str, work: pathlib.Path, modules: pathlib.Path) -> None:
        home = work / "bot"
        home.mkdir()
        shutil.copy(HERE / "probe-dead-body.mjs", home / "bot.mjs")
        os.symlink(modules.resolve(), home / "node_modules")
        self.log = open(work / "bot.log", "w")
        self.proc = subprocess.Popen(
            [node, str(home / "bot.mjs"), "127.0.0.1", str(click.GAME_PORT), BOT],
            cwd=home, stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=self.log, text=True)
        self.q: queue.Queue[str] = queue.Queue()
        threading.Thread(target=self._pump, daemon=True).start()

    def _pump(self) -> None:
        assert self.proc.stdout is not None
        for line in self.proc.stdout:
            self.q.put(line.rstrip("\n"))

    def want(self, said: str, timeout: float) -> None:
        try:
            got = self.q.get(timeout=timeout)
        except queue.Empty:
            sys.exit(f"probe: the bot never said {said!r}")
        if got != said:
            sys.exit(f"probe: the bot said {got!r}, expected {said!r}")

    def say(self, line: str) -> None:
        assert self.proc.stdin is not None
        self.proc.stdin.write(line + "\n")
        self.proc.stdin.flush()

    def quit(self) -> None:
        if self.proc.poll() is None:
            try:
                self.say("quit")
                self.proc.wait(timeout=10)
            except (BrokenPipeError, subprocess.TimeoutExpired):
                self.proc.kill()


def holds(r: click.Rcon, test: str) -> bool:
    return r.cmd(test, "Test passed", "Test failed").startswith("Test passed")


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--jar", required=True, type=pathlib.Path)
    ap.add_argument("--work", required=True, type=pathlib.Path)
    ap.add_argument("--node-modules", required=True, type=pathlib.Path)
    ap.add_argument("--java", default="java")
    ap.add_argument("--node", default="node")
    ap.add_argument("--repeats", type=int, default=3)
    a = ap.parse_args()

    want = versions_pin("minecraft", "server_jar_sha256")
    got = hashlib.sha256(a.jar.read_bytes()).hexdigest()
    if got != want:
        sys.exit(f"probe: {a.jar} is sha256 {got}, pin is {want}")
    if not (a.node_modules / "mineflayer" / "package.json").is_file():
        sys.exit(f"probe: {a.node_modules} carries no mineflayer")
    a.work = a.work.resolve()
    a.work.mkdir(parents=True, exist_ok=False)
    (a.work / "eula.txt").write_text("eula=true\n")
    (a.work / "server.properties").write_text(
        "level-type=minecraft\\:flat\nenable-rcon=true\n"
        f"rcon.port={click.RCON_PORT}\nrcon.password={click.RCON_PASS}\nserver-port={click.GAME_PORT}\n"
        "online-mode=false\ndifficulty=normal\ngenerate-structures=false\n"
        "spawn-protection=0\nmax-tick-time=-1\npause-when-empty-seconds=-1\n"
        "gamemode=adventure\nenforce-secure-profile=false\n")
    log = open(a.work / "server.log", "w")
    proc = subprocess.Popen([a.java, "-Xmx2G", "-jar", str(a.jar.resolve()), "nogui"],
                            cwd=a.work, stdout=log, stderr=subprocess.STDOUT, stdin=subprocess.PIPE)
    bot: Bot | None = None
    try:
        for _ in range(240):
            if "Done (" in (a.work / "server.log").read_text():
                break
            if proc.poll() is not None:
                sys.exit("probe: server exited before Done")
            time.sleep(1)
        else:
            sys.exit("probe: server never reported Done")
        r = click.Rcon(click.RCON_PORT, click.RCON_PASS)
        r.cmd("gamerule spawn_mobs false", "Gamerule ")
        # As a delve runs: the pack is kept through a death (emit/world.rs).
        r.cmd("gamerule keep_inventory true", "Gamerule ")
        r.cmd("gamerule respawn_radius 0", "Gamerule ")
        r.cmd("forceload add 0 0 15 15", "Marked ")
        filled = "Successfully filled"
        r.cmd(f"fill 0 {click.FLOOR_Y} 0 15 {click.FLOOR_Y} 15 minecraft:stone", filled)
        r.cmd(f"setworldspawn {SPAWN[0]} {Y} {SPAWN[1]}", "Set the world spawn point to ")
        r.cmd("scoreboard objectives add probe dummy", "Created new objective ")
        bot = Bot(a.node, a.work, a.node_modules)
        bot.want(f"joined {BOT}", 90)
        r.cmd(f"spawnpoint {BOT} {SPAWN[0]} {Y} {SPAWN[1]}", "Set spawn point ")

        # The control: on a living body every act must show.
        for name, (command, ok, test) in ACTS.items():
            if holds(r, test):
                sys.exit(f"probe: `{name}` holds before it is done")
            r.cmd(command, ok)
            time.sleep(0.2)
            if not holds(r, test):
                print(f"probe: `{name}` does not show on a living body; nothing was measured")
                return 2
            r.cmd(UNDO[name], "")
            time.sleep(0.2)

        seen: dict[str, set[tuple[bool, bool]]] = {n: set() for n in ACTS}
        cameras: set[str] = set()
        for _ in range(a.repeats):
            r.cmd(f"tp {BOT} {DEATH[0]}.5 {Y} {DEATH[1]}.5", "Teleported ")
            time.sleep(1.0)
            r.cmd(f"kill {BOT}", "Killed ")
            bot.want("died", 10)
            if not holds(r, f"execute if data entity {BOT} {{Health:0.0f}}"):
                sys.exit("probe: the bot is not on its death screen")
            corpse: dict[str, bool] = {}
            for name, (command, ok, test) in ACTS.items():
                r.cmd(command, ok)
                corpse[name] = holds(r, test)
            if not holds(r, f"execute if data entity {BOT} {{Health:0.0f}}"):
                sys.exit("probe: a command raised the corpse")
            # A corpse is matched by `@a`, and by `@e` only while it is alive.
            for sel in ("@a", "@e[type=player]", "@p"):
                cameras.add(f"{sel} matches the corpse: {holds(r, f'execute if entity {sel}')}")
            time.sleep(0.5)
            bot.say("respawn")
            bot.want("respawned", 10)
            time.sleep(1.0)
            where = r.cmd(f"data get entity {BOT} Pos", f"{BOT} has the following entity data: ")
            cameras.add(f"the new body stands at {where.split(': ', 1)[1]}")
            for name, (_, _, test) in ACTS.items():
                seen[name].add((corpse[name], holds(r, test)))
            for undo in UNDO.values():
                r.cmd(undo, "")
            time.sleep(0.3)
        disagree = 0
        print(f"{a.repeats} death(s), jar sha256 {got}")
        print("act        on the corpse  on the respawned body  table")
        for name, pairs in seen.items():
            agrees = pairs == {EXPECT.get(name)}
            disagree += not agrees
            for on_corpse, after in sorted(pairs):
                print(f"{name:<10} {'shows' if on_corpse else 'absent':<14} "
                      f"{'kept' if after else 'lost':<22} {'agrees' if agrees else 'DISAGREES'}")
        for line in sorted(cameras):
            print(line)
        print(f"{len(ACTS)} act(s) measured, {disagree} disagreement(s) with the committed table")
        return 1 if disagree else 0
    finally:
        if bot is not None:
            bot.quit()
        if proc.poll() is None and proc.stdin is not None:
            proc.stdin.write(b"stop\n")
            proc.stdin.flush()
        try:
            proc.wait(timeout=60)
        except subprocess.TimeoutExpired:
            proc.kill()


if __name__ == "__main__":
    sys.exit(main())
