//! The engine's own line of chrome: what a player reads while the world is
//! still being built.
//!
//! Every other string the compiler writes itself lives in
//! [`delvewright_dsl::chrome`], with its tables. This one is the engine's
//! because the wait it names is: how the first placement is spread over ticks is
//! the emitter's. It rides the same road — a key under the reserved prefix, the
//! English as the fallback, a row in every language file the delve ships — and
//! covers the languages those tables cover, which a test holds. The
//! translations are unreviewed, as those are.

use std::collections::BTreeMap;

use delvewright_dsl::l10n::{pack_namespace, tag};

/// The key, under [`delvewright_dsl::chrome::RESERVED_PREFIX`].
pub const WORLD_BUILDING: &str = "delvewright.ui.world.building";

const ENGLISH: &str = "The world is still being built. You will be taken in when it is ready.";

const LANGS: &[(&[&str], &str)] = &[
    (&["ar_sa"], "لا يزال العالم قيد البناء. ستدخل إليه حين يجهز."),
    (
        &["bg_bg"],
        "Светът още се изгражда. Ще влезете, щом е готов.",
    ),
    (
        &["ca_es"],
        "El món encara s'està construint. Hi entraràs quan estigui a punt.",
    ),
    (&["cs_cz"], "Svět se ještě staví. Vstoupíš, až bude hotový."),
    (
        &["da_dk"],
        "Verdenen er stadig ved at blive bygget. Du kommer ind, når den er klar.",
    ),
    (
        &["de_at", "de_ch", "de_de"],
        "Die Welt wird noch gebaut. Du kommst hinein, sobald sie fertig ist.",
    ),
    (
        &["el_gr"],
        "Ο κόσμος χτίζεται ακόμα. Θα μπεις μόλις είναι έτοιμος.",
    ),
    (
        &[
            "es_ar", "es_cl", "es_ec", "es_es", "es_mx", "es_uy", "es_ve",
        ],
        "El mundo aún se está construyendo. Entrarás cuando esté listo.",
    ),
    (
        &["fi_fi"],
        "Maailmaa rakennetaan vielä. Pääset sisään, kun se on valmis.",
    ),
    (
        &["fil_ph", "tl_ph"],
        "Itinatayo pa ang mundo. Papasok ka kapag handa na ito.",
    ),
    (
        &["fr_ca", "fr_ch", "fr_fr"],
        "Le monde est encore en construction. Tu y entreras dès qu'il sera prêt.",
    ),
    (&["he_il"], "העולם עדיין נבנה. תיכנסו אליו כשיהיה מוכן."),
    (
        &["hi_in"],
        "दुनिया अभी बन रही है। तैयार होते ही आप उसमें पहुँच जाएँगे।",
    ),
    (&["hu_hu"], "A világ még épül. Amint elkészül, bekerülsz."),
    (
        &["id_id"],
        "Dunia masih dibangun. Kamu akan masuk begitu siap.",
    ),
    (
        &["it_it"],
        "Il mondo è ancora in costruzione. Entrerai appena sarà pronto.",
    ),
    (
        &["ja_jp"],
        "ワールドはまだ建設中です。完成したら中へ移動します。",
    ),
    (
        &["ko_kr"],
        "세계를 아직 짓고 있습니다. 준비되면 안으로 이동합니다.",
    ),
    (
        &["ms_my"],
        "Dunia masih dibina. Anda akan masuk apabila ia siap.",
    ),
    (
        &["nl_be", "nl_nl"],
        "De wereld wordt nog gebouwd. Je gaat naar binnen zodra ze klaar is.",
    ),
    (
        &["no_no"],
        "Verdenen bygges fortsatt. Du kommer inn når den er klar.",
    ),
    (
        &["pl_pl"],
        "Świat jest jeszcze budowany. Wejdziesz, gdy będzie gotowy.",
    ),
    (
        &["pt_br"],
        "O mundo ainda está sendo construído. Você entrará quando ele estiver pronto.",
    ),
    (
        &["pt_pt"],
        "O mundo ainda está a ser construído. Vais entrar quando estiver pronto.",
    ),
    (
        &["ro_ro"],
        "Lumea încă se construiește. Vei intra când e gata.",
    ),
    (
        &["ru_ru"],
        "Мир ещё строится. Вы попадёте в него, когда он будет готов.",
    ),
    (&["sk_sk"], "Svet sa ešte stavia. Vstúpiš, keď bude hotový."),
    (
        &["sv_se"],
        "Världen byggs fortfarande. Du kommer in när den är klar.",
    ),
    (&["th_th"], "โลกยังสร้างไม่เสร็จ เมื่อพร้อมแล้วคุณจะถูกพาเข้าไป"),
    (
        &["tr_tr"],
        "Dünya hâlâ inşa ediliyor. Hazır olunca içeri alınacaksın.",
    ),
    (
        &["uk_ua"],
        "Світ ще будується. Ви потрапите до нього, щойно він буде готовий.",
    ),
    (
        &["vi_vn"],
        "Thế giới vẫn đang được dựng. Bạn sẽ được đưa vào khi xong.",
    ),
    (&["zh_cn"], "世界还在搭建，建好后就会带你进去。"),
    (&["zh_hk", "zh_tw"], "世界還在搭建，建好後就會帶你進去。"),
];

/// The line in a client language, or `None` for one the engine has no table for.
fn rendition(mc_code: &str) -> Option<&'static str> {
    LANGS
        .iter()
        .find(|(codes, _)| codes.contains(&mc_code))
        .map(|(_, s)| *s)
}

/// Every chrome row of the English language file: the format's and this one.
pub fn english_entries() -> BTreeMap<String, String> {
    let mut all = delvewright_dsl::chrome::english_entries();
    all.insert(WORLD_BUILDING.to_string(), ENGLISH.to_string());
    all
}

/// Every chrome row of a language's file, empty where the engine has no table.
pub fn lang_entries(mc_code: &str) -> BTreeMap<String, String> {
    let mut all = delvewright_dsl::chrome::lang_entries(mc_code);
    if let Some(s) = rendition(mc_code) {
        all.insert(WORLD_BUILDING.to_string(), s.to_string());
    }
    all
}

/// The line as the tagged form an emitter lowers, in this delve's key space and
/// this build's language, as [`delvewright_dsl::Chrome::get`] gives the others.
pub fn world_building(campaign_id: &str, language: Option<&str>) -> String {
    let text = language
        .and_then(delvewright_dsl::mclang::mc_lang_code)
        .and_then(rendition)
        .unwrap_or(ENGLISH);
    tag(
        &format!("{}{WORLD_BUILDING}", pack_namespace(campaign_id)),
        text,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The line is rendered in exactly the languages the other chrome is.
    #[test]
    fn it_covers_the_languages_the_chrome_tables_cover() {
        let mut covered = 0;
        for code in delvewright_dsl::mclang::CLIENT_LANGS {
            let tabled = delvewright_dsl::chrome::coverage(code).0 > 0;
            assert_eq!(rendition(code).is_some(), tabled, "{code}");
            covered += usize::from(tabled);
        }
        let codes: usize = LANGS.iter().map(|(c, _)| c.len()).sum();
        assert_eq!(covered, codes, "every row is one client language, once");
        assert!(WORLD_BUILDING.starts_with(delvewright_dsl::chrome::RESERVED_PREFIX));
        assert!(!delvewright_dsl::chrome::english_entries().contains_key(WORLD_BUILDING));
    }

    #[test]
    fn a_bake_reads_its_language_and_a_build_the_english() {
        assert!(world_building("demo", None).contains(ENGLISH));
        assert!(world_building("demo", Some("zh-cn")).contains("世界还在搭建"));
        assert!(world_building("demo", Some("tlh-aa")).contains(ENGLISH));
    }
}
