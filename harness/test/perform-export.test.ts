// spec-0150 round 3: the export and the performer's parser agree.
//
// `crates/delvec/tests/it/perform_export.rs` and `play_proof.rs` hold each fixture below to the
// `critical-path.json` a `delvec` build writes, byte for byte, so the inputs here
// are the compiler's, unchanged. Every input of every `perform` step is asked of
// `parseInput` — the one parse the performer reads a path by — which refuses a
// key its kind does not take and a key its kind needs that is missing.

import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";

import { INPUT_KINDS, parseInput } from "../src/input.ts";

const FIXTURES = [
  "critical-path-format-23-built.json",
  "world-path-1-format-23-built.json",
  "critical-path-format-23-play.json",
];

interface Counted {
  readonly performs: number;
  readonly inputs: number;
  readonly byKind: Map<string, number>;
}

function count(file: string): Counted {
  const raw = JSON.parse(readFileSync(new URL(`./fixtures/${file}`, import.meta.url), "utf8")) as {
    format_version: number;
    steps: { action: string; steps?: unknown[] }[];
  };
  assert.equal(raw.format_version, 23, `${file} is a format-23 path`);
  const byKind = new Map<string, number>();
  let performs = 0;
  let inputs = 0;
  raw.steps.forEach((s, i) => {
    if (s.action !== "perform") return;
    performs += 1;
    assert.ok(Array.isArray(s.steps), `${file} steps/${i}: a perform step carries its inputs`);
    s.steps!.forEach((input, j) => {
      const parsed = parseInput(input, `${file}#/steps/${i}/steps/${j}`);
      inputs += 1;
      byKind.set(parsed.do, (byKind.get(parsed.do) ?? 0) + 1);
    });
  });
  return { performs, inputs, byKind };
}

test("every input the build exports is parsed by the performer's parser, no key unknown and none missing", () => {
  let performs = 0;
  let inputs = 0;
  const byKind = new Map<string, number>();
  for (const f of FIXTURES) {
    const c = count(f);
    assert.ok(c.performs > 0, `${f} holds a perform step`);
    performs += c.performs;
    inputs += c.inputs;
    for (const [k, n] of c.byKind) byKind.set(k, (byKind.get(k) ?? 0) + n);
  }
  const kinds = INPUT_KINDS.map((k) => `${k} ${byKind.get(k) ?? 0}`).join(", ");
  process.stdout.write(
    `perform agreement: ${inputs} input(s) of ${performs} perform step(s) over ${FIXTURES.length} fixture(s) ` +
      `parsed — ${kinds}\n`,
  );
  assert.ok(inputs > 0, "the fixtures bind at least one input");
});
