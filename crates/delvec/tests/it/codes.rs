//! `delvec codes`: the DW-code registry the binary prints is exactly the codes
//! the source declares.
//!
//! The comparison is `tools/ci/check-dw-codes.py --delvec`, run against the
//! binary cargo built for this test — the one reading of a declaration, never a
//! second parse rule here. A declaration written outside `dw_code!` is in the
//! source and missing from the registry, and this test reds.

use crate::common;

use std::collections::BTreeSet;
use std::path::Path;
use std::process::Command;

const BIN: &str = env!("CARGO_BIN_EXE_delvec");

fn rows() -> Vec<serde_json::Value> {
    let out = Command::new(BIN)
        .arg("codes")
        .output()
        .expect("run delvec codes");
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout)
        .expect("utf-8")
        .lines()
        .map(|line| serde_json::from_str(line).expect("one JSON object per line"))
        .collect()
}

#[test]
fn every_line_is_a_code_with_its_properties_in_code_order() {
    let rows = rows();
    assert!(rows.len() > 100, "{} code(s) listed", rows.len());
    let mut previous = String::new();
    for row in &rows {
        let code = row["code"].as_str().expect("code");
        assert!(
            code.len() == 6
                && code.starts_with("DW")
                && code[2..].bytes().all(|b| b.is_ascii_digit()),
            "{row}"
        );
        assert!(code >= previous.as_str(), "{code} after {previous}");
        previous = code.to_string();
        assert!(row["name"].as_str().is_some_and(|n| !n.is_empty()), "{row}");
        assert!(
            row["module"].as_str().is_some_and(|m| !m.is_empty()),
            "{row}"
        );
        let tier = &row["tier"];
        assert!(
            tier.is_null() || tier == "Analysis" || tier == "Build",
            "{row}"
        );
        assert!(
            delvewright_dsl::Kind::NAMES
                .contains(&row["kind"].as_str().expect("every code has a kind")),
            "{row}"
        );
    }
}

#[test]
fn the_registry_is_exactly_the_declared_codes() {
    let repo = Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .expect("the repository root");
    let out = Command::new("python3")
        .arg(repo.join("tools/ci/check-dw-codes.py"))
        .args(["--delvec", BIN])
        .current_dir(repo)
        .output()
        .expect("python3 is required to read the declarations");
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "{stdout}{stderr}");
    assert!(
        stdout.contains(&format!(
            "registry: `delvec codes` lists {} code(s)",
            rows().len()
        )),
        "{stdout}"
    );
}

/// **A build states the codes its engine carries.** `manifest.json` `dw_codes`
/// is what `tools/creator/staging-gate.py` judges a ledger row's `dw` carrier
/// against — the engine that built the tree, never the source the gate reads —
/// so it must be exactly this binary's registry: sorted, once each, nothing
/// added or lost.
#[test]
fn a_build_manifest_states_exactly_the_registry() {
    let out = Path::new(env!("CARGO_TARGET_TMPDIR")).join("codes-manifest");
    let _ = std::fs::remove_dir_all(&out);
    let r = Command::new(BIN)
        .arg("build")
        .arg(common::hello_world_dir())
        .arg("-o")
        .arg(&out)
        .arg("--prefabs")
        .arg(common::prefabs_dir())
        .output()
        .expect("run delvec build");
    assert!(r.status.success(), "{}", String::from_utf8_lossy(&r.stderr));
    let manifest: serde_json::Value =
        serde_json::from_slice(&std::fs::read(out.join("manifest.json")).expect("manifest"))
            .expect("manifest parses");
    let stated: Vec<&str> = manifest["dw_codes"]
        .as_array()
        .expect("`dw_codes` is a list")
        .iter()
        .map(|c| c.as_str().expect("a code is a string"))
        .collect();
    let registry: BTreeSet<String> = rows()
        .iter()
        .map(|row| row["code"].as_str().expect("code").to_string())
        .collect();
    assert_eq!(
        stated,
        registry.iter().map(String::as_str).collect::<Vec<_>>(),
        "manifest `dw_codes` is not the registry, sorted and once each"
    );
}

/// The registry's declarations, by code: the kind each code declares.
fn kinds() -> std::collections::BTreeMap<&'static str, delvewright_dsl::Kind> {
    delvewright_dsl::diagnostic::declared()
        .into_iter()
        .map(|d| (d.code, d.kind))
        .collect()
}

/// **The kinds spec-0151 §7 fixes.** The twelve protection codes are
/// `protection`; the three families ADR-0041 §4.8 moves back are `claim`: a
/// shut way got round (`Shut`), the click-target half of bodies
/// (`Performable`, and `Present` for `DW0896`), and declared-and-inert (twelve of
/// its thirteen members are `claim`, `declared`; `DW0527` reports, its kind
/// naming no intent, because a bundle of exclusive transitions trips it with
/// no hazard). Changing any one kind reds this.
#[test]
fn the_protection_codes_and_the_three_claim_families_hold_their_kind() {
    use delvewright_dsl::{Claim, Kind};
    let kinds = kinds();
    let protection = [
        "DW0322", "DW0342", "DW0355", "DW0388", "DW0473", "DW0478", "DW0891", "DW0899", "DW0938",
        "DW0943", "DW0958", "DW0998",
    ];
    for code in protection {
        assert_eq!(kinds.get(code), Some(&Kind::Protection), "{code}");
    }
    let claims: [(&[&str], Claim); 4] = [
        (&["DW1011", "DW1063"], Claim::Shut),
        (
            &["DW0350", "DW0422", "DW0489", "DW0542", "DW0878"],
            Claim::Performable,
        ),
        (&["DW0896"], Claim::Present),
        (
            &[
                "DW0454", "DW0501", "DW0502", "DW0522", "DW0523", "DW0540", "DW0901", "DW0949",
                "DW0986", "DW0992", "DW0994", "DW0997",
            ],
            Claim::Declared,
        ),
    ];
    let mut bound = protection.len();
    for (codes, claim) in claims {
        for code in codes {
            assert_eq!(kinds.get(code), Some(&Kind::Claim(claim)), "{code}");
            bound += 1;
        }
    }
    println!(
        "bound: {bound} code(s) held of {} in the registry",
        kinds.len()
    );
}

/// **The census is a computation over the registry**, and it sums to the
/// registry's count: every code has exactly one kind, and the six kinds the
/// binary prints are the six this crate declares.
#[test]
fn the_census_by_kind_sums_to_the_registry() {
    let out = Command::new(BIN)
        .arg("codes")
        .output()
        .expect("run delvec codes");
    let stderr = String::from_utf8_lossy(&out.stderr);
    let line = stderr
        .lines()
        .find_map(|l| l.strip_prefix("kinds: "))
        .unwrap_or_else(|| panic!("no census on stderr:\n{stderr}"));
    let rows = rows();
    let mut total = 0usize;
    for (part, name) in line.split(", ").zip(delvewright_dsl::Kind::NAMES) {
        let n: usize = part
            .strip_prefix(&format!("{name} "))
            .and_then(|n| n.parse().ok())
            .unwrap_or_else(|| panic!("`{part}` is not `{name} <n>`"));
        assert_eq!(
            n,
            rows.iter().filter(|r| r["kind"] == name).count(),
            "{name}"
        );
        total += n;
    }
    assert_eq!(total, rows.len());
}

/// **One code, one kind**, also where a second constant tiers a bare code for
/// the build: the constant's kind is the registry's kind for that code.
#[test]
fn a_code_tiered_a_second_time_keeps_the_kind_it_was_declared_with() {
    let kinds = kinds();
    for (code, kind) in [
        (
            delvec::compiler::authored::bodies::DW_AUTHORED_FORBIDDEN.id(),
            delvec::compiler::authored::bodies::DW_AUTHORED_FORBIDDEN.kind(),
        ),
        (
            delvec::compiler::view::camera::DW_RECORD_AT_BUILD.id(),
            delvec::compiler::view::camera::DW_RECORD_AT_BUILD.kind(),
        ),
    ] {
        assert_eq!(kinds.get(code), Some(&kind), "{code}");
    }
}
