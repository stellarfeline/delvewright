//! A campaign carries its own content (spec-0144 §1–§5, round 4): the copy is
//! ordered and exact, every file ships or is refused, every name resolves and
//! expands, and every code of a function is raised at its line and silent on
//! the repaired file.
//!
//! Every campaign here is the hello-world fixture with a `content/` added,
//! built and validated by the binary over the pinned test library.

use crate::common;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const BIN: &str = env!("CARGO_BIN_EXE_delvec");

/// The hello-world campaign at a fresh scratch directory, with `files`
/// (campaign-relative path, bytes) written in the order given.
pub(crate) fn campaign(name: &str, files: &[(&str, &[u8])]) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("content-copy")
        .join(name);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    common::copy_dir_all(&common::hello_world_dir(), &dir);
    for (rel, bytes) in files {
        let p = dir.join(rel);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, bytes).unwrap();
    }
    dir
}

pub(crate) fn run(verb: &str, dir: &Path, extra: &[&str]) -> Output {
    Command::new(BIN)
        .arg(verb)
        .arg(dir)
        .args(extra)
        .arg("--prefabs")
        .arg(common::prefabs_dir())
        .arg("--json")
        .output()
        .expect("run delvec")
}

/// Every diagnostic a `--json` run printed, as `(code, path, message)`.
pub(crate) fn diags(o: &Output) -> Vec<(String, String, String)> {
    String::from_utf8_lossy(&o.stdout)
        .lines()
        .filter_map(|l| serde_json::from_str::<serde_json::Value>(l).ok())
        .filter(|v| v.get("code").is_some())
        .map(|v| {
            (
                v["code"].as_str().unwrap_or("").to_string(),
                v["path"].as_str().unwrap_or("").to_string(),
                v["message"].as_str().unwrap_or("").to_string(),
            )
        })
        .collect()
}

/// The content diagnostics (`DW1145`–`DW1152`) a validate of `dir` raises.
pub(crate) fn content_codes(dir: &Path) -> Vec<(String, String, String)> {
    let o = run("validate", dir, &[]);
    diags(&o)
        .into_iter()
        .filter(|(c, _, _)| {
            ("DW1145"..="DW1152").contains(&c.as_str())
                || ("DW1171"..="DW1176").contains(&c.as_str())
        })
        .collect()
}

pub(crate) fn build(dir: &Path, out: &Path) -> Output {
    run("build", dir, &["-o", out.to_str().unwrap()])
}

/// Every file under `root`, by its `/`-joined path inside it.
pub(crate) fn tree(root: &Path) -> BTreeMap<String, Vec<u8>> {
    fn walk(base: &Path, dir: &Path, out: &mut BTreeMap<String, Vec<u8>>) {
        for e in std::fs::read_dir(dir).unwrap() {
            let p = e.unwrap().path();
            if p.is_dir() {
                walk(base, &p, out);
            } else {
                let rel = p
                    .strip_prefix(base)
                    .unwrap()
                    .to_string_lossy()
                    .replace('\\', "/");
                out.insert(rel, std::fs::read(&p).unwrap());
            }
        }
    }
    let mut out = BTreeMap::new();
    walk(root, root, &mut out);
    out
}

const HELPER: &[u8] = b"# a comment\nscoreboard objectives add own.count dummy\nscoreboard players add #n own.count 1\n";

/// **The same files in two listing orders give one tree, byte for byte**
/// (spec-0144 §2, acceptance 2): the loader's collection reads no listing
/// order, and two campaigns whose `content/` was written in opposite orders
/// build identical trees. A function that holds no name ships byte for byte.
#[test]
fn the_same_files_in_two_listing_orders_build_one_tree() {
    use delvec::compiler::authored::content::{Entry, collect};
    let files: Vec<(&str, &[u8])> = vec![
        ("content/function/helper.mcfunction", HELPER),
        ("content/function/a/deep.mcfunction", b"say deep\n"),
        (
            "content/tags/function/all.json",
            b"{\"values\": [\"{{own:helper}}\", \"hello-world:a/deep\"]}\n",
        ),
    ];
    let listed = |order: &[(&str, &[u8])]| {
        collect(
            order
                .iter()
                .map(|(p, b)| (p.to_string(), Entry::File(b.to_vec()))),
        )
    };
    let mut reversed = files.clone();
    reversed.reverse();
    assert_eq!(listed(&files), listed(&reversed));

    let a = campaign("order-a", &files);
    let b = campaign("order-b", &reversed);
    let (oa, ob) = (a.join("out"), b.join("out"));
    let (ra, rb) = (build(&a, &oa), build(&b, &ob));
    assert!(
        ra.status.success(),
        "{}",
        String::from_utf8_lossy(&ra.stderr)
    );
    assert!(
        rb.status.success(),
        "{}",
        String::from_utf8_lossy(&rb.stderr)
    );
    let (ta, tb) = (tree(&oa), tree(&ob));
    assert_eq!(ta.keys().collect::<Vec<_>>(), tb.keys().collect::<Vec<_>>());
    let differ: Vec<&String> = ta.keys().filter(|k| ta[*k] != tb[*k]).collect();
    assert!(differ.is_empty(), "{differ:?}");
    assert_eq!(
        ta["datapack/data/hello-world/function/helper.mcfunction"], HELPER,
        "a function with no name ships byte for byte"
    );
    assert_eq!(
        ta["datapack/data/hello-world/tags/function/all.json"],
        b"{\"values\": [\"hello-world:helper\", \"hello-world:a/deep\"]}\n",
        "a JSON resource ships as its bytes with each `own` name replaced"
    );
    let ledger: serde_json::Value = serde_json::from_slice(&ta["validation/content.json"]).unwrap();
    assert_eq!(ledger["files"], 3);
    assert_eq!(ledger["functions"], 2);
    assert_eq!(ledger["names"]["own"], 1);
    assert_eq!(ledger["rows"].as_array().unwrap().len(), 3);
    let stderr = String::from_utf8_lossy(&ra.stderr);
    let line = stderr
        .lines()
        .find(|l| l.contains("content binding:"))
        .expect("the build prints its content binding");
    println!("{line}");
    assert!(line.contains("3 file(s) of 2 kind(s)"), "{line}");
    let manifest: serde_json::Value = serde_json::from_slice(&ta["manifest.json"]).unwrap();
    assert!(
        manifest
            .to_string()
            .contains("content/function/helper.mcfunction"),
        "every content file is a manifest input"
    );
}

/// A campaign with no `content/` writes a ledger stating zero.
#[test]
fn a_campaign_with_no_content_states_zero() {
    let dir = campaign("none", &[]);
    let out = dir.join("out");
    let r = build(&dir, &out);
    assert!(r.status.success(), "{}", String::from_utf8_lossy(&r.stderr));
    let ledger: serde_json::Value =
        serde_json::from_slice(&std::fs::read(out.join("validation/content.json")).unwrap())
            .unwrap();
    assert_eq!(ledger["files"], 0);
    assert_eq!(ledger["rows"], serde_json::json!([]));
    assert!(String::from_utf8_lossy(&r.stderr).contains("content binding: 0 file(s) of 0 kind(s)"));
}

/// **Every file ships or is refused** (spec-0144 §1–§2, acceptance 2): a
/// carriage return, a byte-order mark, an upper-case segment, a kind not
/// admitted, a symbolic link and unparseable JSON are each `DW1145`, at the
/// file; the repaired file is silent.
#[test]
fn every_file_that_cannot_ship_is_dw1145() {
    // (case, file, bytes, repaired bytes or none, what the refusal says)
    type Case<'a> = (&'a str, &'a str, &'a [u8], &'a [u8], &'a str);
    let cases: &[Case<'_>] = &[
        (
            "cr",
            "content/function/x.mcfunction",
            b"say a\r\n",
            b"say a\n",
            "carriage return",
        ),
        (
            "bom",
            "content/function/x.mcfunction",
            b"\xEF\xBB\xBFsay a\n",
            b"say a\n",
            "byte-order mark",
        ),
        (
            "upper",
            "content/function/Loud.mcfunction",
            b"say a\n",
            b"",
            "path segment `Loud.mcfunction`",
        ),
        (
            "kind",
            "content/loot_table/x.json",
            b"{}",
            b"",
            "does not admit yet",
        ),
        (
            "json",
            "content/tags/function/x.json",
            b"{\"values\": [",
            b"{\"values\": []}",
            "is not JSON",
        ),
    ];
    let mut red = 0;
    for (name, rel, bad, good, says) in cases {
        let dir = campaign(&format!("ship-{name}"), &[(rel, bad)]);
        let got = content_codes(&dir);
        assert_eq!(got.len(), 1, "{name}: {got:?}");
        assert_eq!(got[0].0, "DW1145", "{name}");
        assert_eq!(got[0].1, *rel, "{name}: at the file");
        assert!(got[0].2.contains(says), "{name}: {}", got[0].2);
        red += 1;
        if !good.is_empty() {
            let dir = campaign(&format!("ship-{name}-repaired"), &[(rel, good)]);
            assert!(content_codes(&dir).is_empty(), "{name} repaired");
        }
    }
    #[cfg(unix)]
    {
        let dir = campaign("ship-link", &[("elsewhere.mcfunction", b"say a\n")]);
        std::fs::create_dir_all(dir.join("content/function")).unwrap();
        std::os::unix::fs::symlink(
            dir.join("elsewhere.mcfunction"),
            dir.join("content/function/linked.mcfunction"),
        )
        .unwrap();
        let got = content_codes(&dir);
        assert_eq!(got.len(), 1, "{got:?}");
        assert_eq!(got[0].0, "DW1145");
        assert!(got[0].2.contains("symbolic link"), "{}", got[0].2);
        red += 1;
    }
    println!("DW1145: {red} refusal arm(s) raised at the file");
}

/// **Each code of a function is raised at its line and silent on the
/// repaired file** (spec-0144 §4–§5, acceptance 3 and 6).
#[test]
fn each_code_is_raised_at_its_line_and_silent_on_the_repaired_file() {
    // (case, file, bad, good, code, path the diagnostic names)
    let cases: &[(&str, &str, &str, &str, &str, &str)] = &[
        (
            "unclosed",
            "content/function/f.mcfunction",
            "say a\nparticle minecraft:flame {{pos:anchor/exit\n",
            "say a\nparticle minecraft:flame {{pos:anchor/exit}}\n",
            "DW1146",
            "content/function/f.mcfunction:2:26",
        ),
        (
            "no-such-kind",
            "content/function/f.mcfunction",
            "particle minecraft:flame {{spot:anchor/exit}}\n",
            "particle minecraft:flame {{pos:anchor/exit}}\n",
            "DW1146",
            "content/function/f.mcfunction:1:26",
        ),
        (
            "names-nothing",
            "content/function/f.mcfunction",
            "particle minecraft:flame {{pos:anchor/nowhere}}\n",
            "particle minecraft:flame {{pos:anchor/exit}}\n",
            "DW1146",
            "content/function/f.mcfunction:1:26",
        ),
        (
            "a-point-asked-of-a-box",
            "content/function/f.mcfunction",
            "particle minecraft:flame {{pos:anchor/door}}\n",
            "particle minecraft:flame {{pos:anchor/exit}}\n",
            "DW1146",
            "content/function/f.mcfunction:1:26",
        ),
        (
            "a-pos-in-json",
            "content/tags/function/t.json",
            "{\"values\": [\"{{pos:anchor/exit}}\"]}\n",
            "{\"values\": []}\n",
            "DW1146",
            "content/tags/function/t.json:1:14",
        ),
        (
            "a-line-the-game-does-not-parse",
            "content/function/f.mcfunction",
            "say a\nsay b\nnot_a_command at all\n",
            "say a\nsay b\nsay c\n",
            "DW1147",
            "content/function/f.mcfunction:3",
        ),
        (
            "a-line-above-a-functions-level",
            "content/function/f.mcfunction",
            "stop\n",
            "say stop\n",
            "DW1147",
            "content/function/f.mcfunction:1",
        ),
        (
            "a-macro-line-above-the-level",
            "content/function/f.mcfunction",
            "$op $(name)\n",
            "$say $(name)\n",
            "DW1147",
            "content/function/f.mcfunction:1",
        ),
        (
            "a-call-to-a-function-it-does-not-hold",
            "content/function/f.mcfunction",
            "function hello-world:nowhere\n",
            "function hello-world:f\n",
            "DW1148",
            "content/function/f.mcfunction:1",
        ),
        (
            "a-block-the-game-lacks",
            "content/function/f.mcfunction",
            "execute if block ~ ~ ~ minecraft:moonstone run say m\n",
            "execute if block ~ ~ ~ minecraft:stone run say m\n",
            "DW1148",
            "content/function/f.mcfunction:1",
        ),
        (
            "a-tag-value-it-does-not-hold",
            "content/tags/function/t.json",
            "{\"values\": [\"minecraft:tick\"]}\n",
            "{\"values\": []}\n",
            "DW1148",
            "content/tags/function/t.json#/values/0",
        ),
        (
            "a-fill-that-drops-what-it-breaks",
            "content/function/f.mcfunction",
            "fill {{box:anchor/door}} minecraft:air destroy\n",
            "execute if blocks {{box:anchor/door}} {{pos:anchor/exit}} all run say same\n",
            "DW1149",
            "content/function/f.mcfunction:1",
        ),
        (
            "a-setblock-at-a-number",
            "content/function/f.mcfunction",
            "setblock 4 65 6 minecraft:stone\n",
            "setblock {{pos:anchor/exit}} minecraft:stone\n",
            "DW1171",
            "content/function/f.mcfunction:1",
        ),
        (
            "a-score-of-the-engines",
            "content/function/f.mcfunction",
            "scoreboard players set #x dw.sys 1\n",
            "scoreboard players set #x own.sys 1\n",
            "DW1150",
            "content/function/f.mcfunction:1",
        ),
        (
            "an-objective-a-macro-names",
            "content/function/f.mcfunction",
            "$scoreboard players set #x $(o) 1\n",
            "$scoreboard players set $(who) own.o 1\n",
            "DW1150",
            "content/function/f.mcfunction:1",
        ),
        (
            "an-engine-rule",
            "content/function/f.mcfunction",
            "gamerule keep_inventory true\n",
            "gamerule keep_inventory\n",
            "DW1150",
            "content/function/f.mcfunction:1",
        ),
        (
            "a-function-that-reloads-the-server",
            "content/function/f.mcfunction",
            "reload\n",
            "say reload\n",
            "DW1151",
            "content/function/f.mcfunction:1",
        ),
    ];
    for (name, rel, bad, good, code, at) in cases {
        let dir = campaign(&format!("code-{name}"), &[(rel, bad.as_bytes())]);
        let got = content_codes(&dir);
        assert_eq!(got.len(), 1, "{name}: {got:#?}");
        assert_eq!(got[0].0, *code, "{name}: {}", got[0].2);
        assert_eq!(got[0].1, *at, "{name}: {}", got[0].2);
        let dir = campaign(&format!("code-{name}-repaired"), &[(rel, good.as_bytes())]);
        let got = content_codes(&dir);
        assert!(got.is_empty(), "{name} repaired: {got:#?}");
    }
    println!(
        "content codes: {} case(s) raised at their line and silent repaired",
        cases.len()
    );
}

/// **The two arms of `DW1150` that need the emitted tree** (spec-0144 §2,
/// §5.3): a path the emitter also writes, naming both; a store an emitted line
/// of this build names.
#[test]
fn the_build_refuses_what_the_engine_wrote() {
    // A path the emitter writes: the delve's own `tick`.
    let dir = campaign(
        "collide",
        &[("content/function/tick.mcfunction", b"say mine\n")],
    );
    let r = build(&dir, &dir.join("out"));
    assert_eq!(
        r.status.code(),
        Some(3),
        "{}",
        String::from_utf8_lossy(&r.stdout)
    );
    let d = diags(&r);
    assert_eq!(d[0].0, "DW1150", "{d:?}");
    assert!(
        d[0].2
            .contains("datapack/data/hello-world/function/tick.mcfunction")
            && d[0].2.contains("content/function/tick.mcfunction"),
        "names both: {}",
        d[0].2
    );
    // A storage an emitted line names, in the campaign's own namespace.
    let plain = campaign("plain", &[]);
    let out = plain.join("out");
    assert!(build(&plain, &out).status.success());
    let r = delvec::compiler::reserved::reserved(&tree(&out));
    let held =
        delvec::compiler::reserved::Held::Store(delvec::compiler::writes::StoreKind::Storage);
    let engines: Vec<&String> = r
        .emitted()
        .get(&held)
        .into_iter()
        .flatten()
        .filter(|s| s.starts_with("hello-world:"))
        .collect();
    println!("storages the emitted tree names in the campaign's namespace: {engines:?}");
    let storage = engines
        .first()
        .expect("the emitted tree names a storage in the campaign's namespace");
    let line = format!("data modify storage {storage} own set value 1\n");
    let dir = campaign(
        "emitted-store",
        &[("content/function/f.mcfunction", line.as_bytes())],
    );
    assert!(
        content_codes(&dir).is_empty(),
        "validate cannot see the emitted tree"
    );
    let r = build(&dir, &dir.join("out"));
    assert_eq!(r.status.code(), Some(3));
    let d = diags(&r);
    assert_eq!(d[0].0, "DW1150", "{d:?}");
    assert!(
        d[0].2.contains("an emitted line of this build names"),
        "{}",
        d[0].2
    );
}

/// **Names expand in the built world** (spec-0144 §4): each kind is replaced
/// by its shape's text, no `{{` is left in the player tree, and `delvec names`
/// lists every name the content uses.
#[test]
fn names_expand_and_none_is_left() {
    let f = "particle minecraft:flame {{pos:anchor/exit}}\n\
             execute if blocks {{box:anchor/door}} {{pos:anchor/exit}} all run say same\n\
             execute if entity @a[{{within:area/keep}}] run say someone keeps\n\
             execute if entity {{body:npc/keeper}} run say keeper\n\
             function {{own:helper}}\n";
    let dir = campaign(
        "names",
        &[
            ("content/function/names.mcfunction", f.as_bytes()),
            ("content/function/helper.mcfunction", b"say helped\n"),
        ],
    );
    let out = dir.join("out");
    let r = build(&dir, &out);
    assert!(r.status.success(), "{}", String::from_utf8_lossy(&r.stdout));
    let t = tree(&out);
    let shipped =
        String::from_utf8(t["datapack/data/hello-world/function/names.mcfunction"].clone())
            .unwrap();
    println!("{shipped}");
    let lines: Vec<&str> = shipped.lines().collect();
    let ints = |s: &str| s.split(' ').all(|w| w.parse::<i32>().is_ok());
    let pos = lines[0].strip_prefix("particle minecraft:flame ").unwrap();
    assert!(ints(pos) && pos.split(' ').count() == 3, "{pos}");
    let bx = lines[1]
        .strip_prefix("execute if blocks ")
        .unwrap()
        .split(' ')
        .take(6)
        .collect::<Vec<_>>()
        .join(" ");
    assert!(ints(&bx), "{bx}");
    assert!(
        lines[2].starts_with("execute if entity @a[x=")
            && lines[2].ends_with("] run say someone keeps")
            && lines[2].contains(",dz="),
        "{}",
        lines[2]
    );
    assert!(
        lines[3].contains("@e[tag=dw_npc_keeper,type=!minecraft:interaction,limit=1]"),
        "{}",
        lines[3]
    );
    assert_eq!(lines[4], "function hello-world:helper");
    let left: Vec<&String> = t
        .iter()
        .filter(|(k, v)| {
            k.starts_with("datapack/")
                && std::str::from_utf8(v).is_ok_and(|text| text.contains("{{"))
        })
        .map(|(k, _)| k)
        .collect();
    assert!(left.is_empty(), "a `{{{{` in the player tree: {left:?}");
    let ledger: serde_json::Value = serde_json::from_slice(&t["validation/content.json"]).unwrap();
    for (k, n) in [
        ("pos", 2),
        ("box", 1),
        ("within", 1),
        ("body", 1),
        ("own", 1),
    ] {
        assert_eq!(ledger["names"][k], n, "{k}");
    }

    let o = run("names", &dir, &[]);
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    let rows: Vec<serde_json::Value> = serde_json::from_slice(&o.stdout).unwrap();
    let offered: Vec<&str> = rows.iter().map(|r| r["name"].as_str().unwrap()).collect();
    for used in [
        "{{pos:anchor/exit}}",
        "{{box:anchor/door}}",
        "{{within:area/keep}}",
        "{{body:npc/keeper}}",
        "{{own:helper}}",
    ] {
        assert!(offered.contains(&used), "{used} in {offered:?}");
    }
    let mut sorted = offered.clone();
    sorted.sort();
    assert_eq!(offered, sorted, "rows in ascending order of the name");
    assert!(
        !offered.contains(&"{{pos:anchor/door}}"),
        "a region is not offered as a point"
    );
    assert!(
        rows.iter()
            .all(|r| !r["declared"].as_str().unwrap().is_empty()),
        "every row says where its thing is declared"
    );
    println!("delvec names: {} name(s) offered", rows.len());
}

/// The hello-world campaign with one flag a quest sets, a party datum and a
/// player datum declared, and `files` written under it.
fn story_campaign(name: &str, files: &[(&str, &[u8])]) -> PathBuf {
    let dir = campaign(name, files);
    let path = dir.join("quests.json");
    let mut q: serde_json::Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    q["content"]["quests"][0]["on_complete"]
        .as_array_mut()
        .unwrap()
        .push(serde_json::json!({
            "type": "set-flag",
            "flag": "flag/gate-open",
            "happening": {"text": "the gate is open", "verb": "opens"},
        }));
    for (datum, flag) in [
        ("state/laps", "flag/lapped"),
        ("state/tokens", "flag/staked"),
    ] {
        let list = q["content"]["quests"][0]["on_complete"]
            .as_array_mut()
            .unwrap();
        list.push(serde_json::json!({
            "type": "set-state",
            "state": datum,
            "value": 3,
            "happening": {"text": "the count moves", "verb": "learns"},
        }));
        list.push(serde_json::json!({
            "type": "set-flag",
            "flag": flag,
            "when": {"requires_state": [{"state": datum, "op": "at-least", "value": 1}]},
            "happening": {"text": "the count is read", "verb": "learns"},
        }));
    }
    q["content"]["state"] = serde_json::json!([
        {"id": "state/laps", "scope": "party", "initial": 0, "note": "laps run"},
        {"id": "state/tokens", "scope": "player", "initial": 0, "note": "tokens held"},
    ]);
    std::fs::write(&path, serde_json::to_vec_pretty(&q).unwrap()).unwrap();
    dir
}

/// **The `score` name** (spec-0145 §6, acceptance 11): a function reads a flag, a
/// party datum and a player datum by name and ships with no `{{`; each expands
/// to the holder and objective the gate reduction reads it by; `delvec names`
/// prints one `score` row per flag and datum with no holder or objective; a
/// write through the name is `DW1150` at `delvec validate`, and a name of
/// neither a flag nor a datum is `DW1146`.
#[test]
fn a_score_name_reads_a_flag_and_a_datum_and_a_write_through_it_is_refused() {
    let f = "execute if score {{score:flag/gate-open}} matches 1 run say open\n\
             execute if score {{score:state/laps}} matches 3.. run say laps\n\
             execute store result score #n own.n run scoreboard players get {{score:state/tokens}}\n";
    let dir = story_campaign(
        "score-names",
        &[("content/function/f.mcfunction", f.as_bytes())],
    );
    let out = dir.join("out");
    let r = build(&dir, &out);
    assert!(r.status.success(), "{}", String::from_utf8_lossy(&r.stdout));
    let t = tree(&out);
    let shipped =
        String::from_utf8(t["datapack/data/hello-world/function/f.mcfunction"].clone()).unwrap();
    assert_eq!(
        shipped,
        "execute if score #party dw.f_gate_open matches 1 run say open\n\
         execute if score #party dw.s_laps matches 3.. run say laps\n\
         execute store result score #n own.n run scoreboard players get @s dw.s_tokens\n"
    );
    assert!(
        t.iter()
            .filter(|(k, _)| k.starts_with("datapack/"))
            .all(|(_, v)| !std::str::from_utf8(v).is_ok_and(|x| x.contains("{{"))),
        "a `{{{{` in the player tree"
    );
    let ledger: serde_json::Value = serde_json::from_slice(&t["validation/content.json"]).unwrap();
    assert_eq!(ledger["names"]["score"], 3);

    let o = run("names", &dir, &[]);
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    let rows: Vec<serde_json::Value> = serde_json::from_slice(&o.stdout).unwrap();
    let score: Vec<&str> = rows
        .iter()
        .filter(|r| r["kind"] == "score")
        .map(|r| r["name"].as_str().unwrap())
        .collect();
    assert_eq!(
        score,
        [
            "{{score:flag/gate-open}}",
            "{{score:flag/lapped}}",
            "{{score:flag/staked}}",
            "{{score:state/laps}}",
            "{{score:state/tokens}}"
        ]
    );
    for r in rows.iter().filter(|r| r["kind"] == "score") {
        let all = r.to_string();
        assert!(
            !all.contains("#party") && !all.contains("dw."),
            "a score row prints no holder or objective: {all}"
        );
    }

    for (name, line, code) in [
        (
            "write-a-flag",
            "scoreboard players set {{score:flag/gate-open}} 0\n",
            "DW1150",
        ),
        (
            "write-a-datum",
            "scoreboard players add {{score:state/laps}} 1\n",
            "DW1150",
        ),
        (
            "write-a-player-datum",
            "scoreboard players set {{score:state/tokens}} 9\n",
            "DW1150",
        ),
        (
            "no-such-flag",
            "execute if score {{score:flag/nowhere}} matches 1 run say x\n",
            "DW1146",
        ),
    ] {
        let dir = story_campaign(
            &format!("score-{name}"),
            &[("content/function/f.mcfunction", line.as_bytes())],
        );
        let got = content_codes(&dir);
        assert_eq!(got.len(), 1, "{name}: {got:#?}");
        assert_eq!(got[0].0, code, "{name}: {}", got[0].2);
        assert!(
            got[0].1.starts_with("content/function/f.mcfunction:1"),
            "{name}: {}",
            got[0].1
        );
    }
    let dir = story_campaign(
        "score-read-only",
        &[(
            "content/function/f.mcfunction",
            b"execute if score {{score:flag/gate-open}} matches 1 run say open\n",
        )],
    );
    assert!(content_codes(&dir).is_empty(), "the read is free");
}

/// **A `custom_data` key under the engine's prefix on an authored stack is
/// `DW1150`, at its pointer** (spec-0144 §5.3, §7); a key outside it is
/// admitted.
#[test]
fn a_custom_data_key_under_the_engines_prefix_is_refused_at_its_pointer() {
    let with = |key: &str| -> PathBuf {
        let dir = campaign(&format!("custom-data-{key}"), &[]);
        common::patch_file(&dir.join("classes.json"), |v| {
            v["content"]["classes"][0]["kit"][0]["components"] =
                serde_json::json!({ "custom_data": { key: 1 } });
        });
        dir
    };
    let o = run("validate", &with("dw_collect"), &[]);
    let d: Vec<_> = diags(&o)
        .into_iter()
        .filter(|(c, _, _)| c == "DW1150")
        .collect();
    assert_eq!(d.len(), 1, "{d:?}");
    assert!(
        d[0].1.ends_with("/kit/0/components/custom_data/dw_collect"),
        "{}",
        d[0].1
    );
    let o = run("validate", &with("page"), &[]);
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stdout));
}

/// **An emission check never reads an authored function** (spec-0144 §2,
/// `compiler::finished`): each line here would trip a check that proves an
/// invariant of the engine's own emission if the engine had written it — an
/// unguarded positional player selector (`DW0926`), a box selector without the
/// fixture exclusion (`DW0545`), a lasting write onto the players present
/// (`DW1126`), a pick of one player (`DW1127`), a translation tag outside a
/// component (`DW0185`) — and in authored content each builds, its binding
/// stating the authored file withheld.
#[test]
fn an_emission_check_never_reads_an_authored_function() {
    let cases: &[(&str, &str)] = &[
        (
            "DW0926",
            "execute if entity @a[{{within:area/keep}}] run say someone keeps\n",
        ),
        (
            "DW0545",
            "execute if entity @e[{{within:area/keep}}] run say something keeps\n",
        ),
        ("DW1126", "tag @a add own.seen\n"),
        ("DW1127", "execute as @r run tag @s add own.picked\n"),
        ("DW0185", "say \u{E000}own.key\u{E000}\n"),
    ];
    for (code, line) in cases {
        let dir = campaign(
            &format!("emission-{code}"),
            &[("content/function/free.mcfunction", line.as_bytes())],
        );
        let r = build(&dir, &dir.join("out"));
        assert!(
            r.status.success(),
            "{code}: an authored `{}` is refused: {:?}",
            line.trim(),
            diags(&r)
        );
        let stderr = String::from_utf8_lossy(&r.stderr);
        let binding = stderr
            .lines()
            .find(|l| l.contains("finished-tree binding:"))
            .expect("the build prints the finished-tree binding");
        assert!(binding.contains("1 authored file(s)"), "{binding}");
    }
    println!(
        "emission checks: {} authored line(s) that would trip one build",
        cases.len()
    );
}

/// **A game check's refusal of an authored function is the author's**
/// (spec-0144 §2, `compiler::finished`): a call cycle (`DW0984`) and a read of
/// a score entry nothing creates (`DW0495`) are refused at the authored file
/// and line, in words that never say the engine is defective, and the repaired
/// file builds.
#[test]
fn a_game_checks_refusal_of_an_authored_function_is_the_authors() {
    // (code, file, bad, repaired, the line it is at)
    let cases: &[(&str, &str, &str, &str, usize)] = &[
        (
            "DW0984",
            "content/function/again.mcfunction",
            "say once\nfunction {{own:again}}\n",
            "say once\n",
            2,
        ),
        (
            "DW0495",
            "content/function/read.mcfunction",
            "scoreboard objectives add own.n dummy\nexecute if score #k own.n matches 0 run say zero\n",
            "scoreboard objectives add own.n dummy\nscoreboard players add #k own.n 0\nexecute if score #k own.n matches 0 run say zero\n",
            2,
        ),
    ];
    for (code, rel, bad, good, line) in cases {
        let dir = campaign(&format!("game-{code}"), &[(rel, bad.as_bytes())]);
        let r = build(&dir, &dir.join("out"));
        let d = diags(&r);
        assert_eq!(r.status.code(), Some(3), "{code}: {d:?}");
        assert_eq!(d[0].0, *code, "{d:?}");
        let at = format!("`{rel}` line {line}:");
        assert!(
            d[0].2.starts_with(&at)
                && d[0].2.contains(&format!("(at {rel}:{line})"))
                && !d[0].2.contains("ENGINE SELF-CHECK")
                && !d[0].2.contains("defect in delvec"),
            "{code}: {}",
            d[0].2
        );
        let dir = campaign(&format!("game-{code}-repaired"), &[(rel, good.as_bytes())]);
        let r = build(&dir, &dir.join("out"));
        assert!(r.status.success(), "{code} repaired: {:?}", diags(&r));
    }
}
