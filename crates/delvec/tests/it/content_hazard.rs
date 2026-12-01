//! spec-0148 §10, round 3 — **a hazard the content deals**: `dealt_by` on a
//! lethal volume, the name `{{caught:<id>}}` with its row in `delvec names`,
//! `DW1146` for a `caught` name of a volume the engine deals, and `DW1175`
//! for a volume the content deals in which nothing harms.
//!
//! Every campaign here is the `lethal-volume` fixture, whose one volume is
//! `lethal/the-burn`, with `dealt_by` set as each case says and `files`
//! (campaign-relative path, bytes) beside its documents.

use crate::common;

use std::collections::BTreeMap;

use delvec::compiler::authored::content;
use delvec::compiler::authored::names::NameKind;
use delvec::compiler::load::load_campaign_dir;
use delvec::compiler::registry::PrefabRegistry;
use delvewright_dsl::{Campaign, DealtBy, Diagnostic, parse_campaign};

fn prefabs() -> PrefabRegistry {
    PrefabRegistry::load_dir(&common::prefabs_dir()).unwrap()
}

/// The fixture, its volume dealt by `dealt_by`, with `files` as inputs.
fn campaign(dealt_by: DealtBy, files: &[(&str, &str)]) -> (Campaign, BTreeMap<String, Vec<u8>>) {
    let dir = common::compiler_fixtures_dir().join("lethal-volume");
    let loaded = load_campaign_dir(&dir).unwrap();
    let mut c = parse_campaign(&loaded.raw).expect("fixture parses");
    c.quests.content.lethal_volumes[0].dealt_by = dealt_by;
    let mut inputs = loaded.inputs;
    for (rel, text) in files {
        inputs.insert((*rel).to_string(), text.as_bytes().to_vec());
    }
    (c, inputs)
}

/// The `content/` diagnostics `validate` raises.
fn diags(c: &Campaign, inputs: &BTreeMap<String, Vec<u8>>) -> Vec<Diagnostic> {
    content::check(c, &prefabs(), &content::from_inputs(inputs)).0
}

fn codes(d: &[Diagnostic]) -> Vec<&str> {
    d.iter().map(|x| x.code.as_str()).collect()
}

const HURT: &str = "content/function/burn.mcfunction";

/// **`DW1175`, red and green**: a volume the content deals with no line that
/// harms in it is refused at its `dealt_by`; a `damage` of its caught members
/// lifts it (the line itself stays `DW1149` until the `hurt` form is read,
/// spec-0148 round 6); a `summon` of a striking type lifts it too; the same
/// volume dealt by the engine is never asked.
#[test]
fn a_hazard_the_content_deals_that_nothing_harms_in_is_dw1175() {
    let (c, i) = campaign(DealtBy::Content, &[]);
    let d = diags(&c, &i);
    let hit: Vec<&Diagnostic> = d.iter().filter(|x| x.code.as_str() == "DW1175").collect();
    assert_eq!(hit.len(), 1, "{d:#?}");
    assert_eq!(hit[0].path, "/content/lethal_volumes/0/dealt_by");
    assert!(
        hit[0].message.contains("{{caught:lethal/the-burn}}"),
        "{}",
        hit[0].message
    );

    let (c, i) = campaign(
        DealtBy::Content,
        &[(
            HURT,
            "execute as {{caught:lethal/the-burn}} run damage @s 4 minecraft:on_fire\n",
        )],
    );
    let d = diags(&c, &i);
    assert!(!codes(&d).contains(&"DW1175"), "{d:#?}");
    assert!(
        codes(&d).contains(&"DW1149"),
        "the hurt line is not read yet: {d:#?}"
    );

    let (c, i) = campaign(
        DealtBy::Content,
        &[(
            HURT,
            "execute positioned {{pos:anchor/exit}} run summon minecraft:arrow ~ ~1 ~\n",
        )],
    );
    let d = diags(&c, &i);
    assert!(
        !codes(&d).contains(&"DW1175"),
        "a striking body harms: {d:#?}"
    );

    // A `damage` aimed elsewhere harms nothing in the volume.
    let (c, i) = campaign(
        DealtBy::Content,
        &[(HURT, "execute as @a run damage @s 4\n")],
    );
    assert!(codes(&diags(&c, &i)).contains(&"DW1175"));

    let (c, i) = campaign(DealtBy::Engine, &[]);
    assert!(!codes(&diags(&c, &i)).contains(&"DW1175"));
}

/// **The name `caught`**: offered once per volume the content deals, with
/// the selector of the tag its membership keeps; a `caught` name of a volume
/// the engine deals is `DW1146` in words of its own; one of an id that names
/// no volume is `DW1146` as any unresolved name is.
#[test]
fn caught_is_offered_for_a_volume_the_content_deals_and_refused_for_the_engines() {
    let (c, i) = campaign(DealtBy::Content, &[]);
    let offers = content::offers(&c, &prefabs(), &content::from_inputs(&i));
    let rows: Vec<_> = offers
        .rows()
        .filter(|o| o.kind == NameKind::Caught)
        .collect();
    assert_eq!(rows.len(), 1, "one row per volume the content deals");
    assert_eq!(rows[0].text(), "{{caught:lethal/the-burn}}");
    assert_eq!(rows[0].declared, "quests.json /content/lethal_volumes/0");
    assert_eq!(
        offers.stand_in(NameKind::Caught, "lethal/the-burn"),
        "@a[tag=dw_caught_the_burn]"
    );

    let line = "execute as {{caught:lethal/the-burn}} run say caught\n";
    let (c, i) = campaign(DealtBy::Engine, &[(HURT, line)]);
    let offers = content::offers(&c, &prefabs(), &content::from_inputs(&i));
    assert_eq!(
        offers.rows().filter(|o| o.kind == NameKind::Caught).count(),
        0
    );
    let d = diags(&c, &i);
    let hit: Vec<&Diagnostic> = d.iter().filter(|x| x.code.as_str() == "DW1146").collect();
    assert_eq!(hit.len(), 1, "{d:#?}");
    assert!(
        hit[0].message.contains("the engine deals"),
        "{}",
        hit[0].message
    );

    let (c, i) = campaign(
        DealtBy::Content,
        &[(HURT, "execute as {{caught:lethal/none}} run say x\n")],
    );
    let d = diags(&c, &i);
    assert!(codes(&d).contains(&"DW1146"), "{d:#?}");
    let (c, i) = campaign(DealtBy::Content, &[(HURT, line)]);
    assert!(!codes(&diags(&c, &i)).contains(&"DW1146"));
}

/// **`dealt_by` in the document**: `engine` is the default and is never
/// written back, so a campaign that does not opt in serializes as it did.
#[test]
fn dealt_by_defaults_to_the_engine_and_is_left_out_when_written() {
    let (c, _) = campaign(DealtBy::Engine, &[]);
    let v = &c.quests.content.lethal_volumes[0];
    assert_eq!(v.dealt_by, DealtBy::Engine);
    let json = serde_json::to_value(v).unwrap();
    assert!(json.get("dealt_by").is_none(), "{json}");
    let (c, _) = campaign(DealtBy::Content, &[]);
    let json = serde_json::to_value(&c.quests.content.lethal_volumes[0]).unwrap();
    assert_eq!(json["dealt_by"], "content");
}
