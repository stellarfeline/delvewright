//! **Every production decline of the campaign's premises, enumerated.**
//!
//! `Premises::of_plan` makes forgetting a premise impossible — you cannot
//! state a subset — but `Premises::geometry_only` is still a way to decline
//! the whole set, and a decline nobody has to write down is the original
//! defect with a better name. So the production call sites are listed here
//! with their counts, and a new one reds this test until it is added.
//!
//! The point is not the numbers. It is that adding a decline is an edit to
//! this list, which a reviewer reads, rather than an absence, which nobody
//! can see. Each entry's reason lives at its call site, in a comment beside
//! the call; this test only insists that the entry exists.
//!
//! The population is the package's sources (`crates/delvec/src`, the
//! compiler and the binary that mounts it), each read as its production text
//! ([`common::source_scan`]): a synthetic world in a unit test has no
//! campaign behind it and nothing to state.

use crate::common;

#[test]
fn premise_declines_are_enumerated() {
    // (file under `src/`, how many production call sites) — the path, not
    // the file name: `mod.rs` names more than one file.
    const EXPECTED: &[(&str, usize)] = &[
        // `blockout.rs`: the stage-5 battery's `open` and `sealed` worlds,
        // which carry their own sealing authority; `DW0838`'s one derivation
        // of a world from walled blocks (`derive` in `crossings`, taking the
        // body's premises, `Premises::with_body_of`), which builds the world
        // with every allocated opening walled, the same world with the
        // commons' floor walled too, and the same world with a stand-in's
        // open sides walled; and the stairwell pass,
        // which asks only whether one step between two courses of a stair
        // is a body move over the mass as laid — a question about geometry
        // inside the stair's own box, with no campaign premise to consult.
        ("compiler/blockout.rs", 4),
        // `edit.rs`: a `relight` verb's own darkness survey.
        ("compiler/edit.rs", 1),
        // `light.rs`: the relight pass's darkness survey.
        ("compiler/light.rs", 1),
        // `compiler/nav/width.rs`: the clear-width check's window of blocks
        // round each way (spec-0120): whether a body can be in a column is a
        // fact of the blocks there in one state, and no horizon, volume or
        // gate premise changes the width a structure takes.
        // `compiler/nav/census.rs`: the piece census (spec-0123 §3.5) reads
        // what a body cannot be in beside a door and what a face is made of —
        // a fact of the blocks, measured for the review and refusing nothing,
        // which no horizon, volume or gate of the campaign changes.
        ("compiler/nav/census.rs", 1),
        ("compiler/nav/width.rs", 1),
        // `compiler/nav/world/courses.rs`: a course of the one-answer
        // agreement is a few blocks laid in a vacuum and asked where a body
        // rests, through the real classifier — no horizon, volume or gate is
        // in the question.
        ("compiler/nav/world/courses.rs", 1),
        // `compiler/nav/world/mod.rs`: the synthetic constructors' own door
        // (`from_solid_and_flooded`), which every unit-test world goes
        // through; and `World::of_piece`, ONE piece's own blocks judged before
        // any campaign places it — no horizon, no volume, no gate; the piece's
        // blocks are the question. Every per-piece reader goes through it: the
        // grammar's gates and edge proofs (`grammar::nav::body_world`), the
        // sculpt's pocket proof and entry walk, the light probe and the
        // enclosure survey.
        ("compiler/nav/world/mod.rs", 2),
    ];

    let src = common::repo_root().join("crates/delvec/src");
    let files = common::source_scan::production_sources(&src);
    assert!(
        files.len() > 20,
        "the population is the crate's sources, not a handful: {}",
        files.len()
    );

    let mut found: Vec<(String, usize)> = Vec::new();
    for (rel, prod) in &files {
        // The definition itself is `pub fn geometry_only`, never a call.
        let n = prod.matches("Premises::geometry_only()").count();
        if n > 0 {
            found.push((rel.clone(), n));
        }
    }
    // Order by path, as EXPECTED is.
    found.sort();
    let expected: Vec<(String, usize)> = EXPECTED
        .iter()
        .map(|(f, n)| ((*f).to_string(), *n))
        .collect();
    assert_eq!(
        found,
        expected,
        "a production world declines the campaign's premises somewhere this \
         list does not name. That is legitimate — say WHY at the call site, \
         then add it here. It is not legitimate to leave it unlisted: the \
         whole reason `Premises` exists is that a premise nobody has to \
         mention is a premise that goes missing. ({} source file(s) examined)",
        files.len()
    );
}

/// The rule the scan reads production through removes the item a column-zero
/// `#[cfg(test)]` applies to and nothing after it — the defect it replaces
/// stopped at the first such attribute and dropped every production item below
/// a test-only helper.
#[test]
fn a_test_only_item_removes_itself_and_nothing_after_it() {
    use common::source_scan::production;
    let text = "fn a() {}\n#[cfg(test)]\nfn helper() -> &'static str {\n    \"} not the end\"\n}\nfn b() { let _ = '}'; }\n#[cfg(test)]\nmod tests;\nconst C: [u8; 2] = [1, 2];\n#[cfg(test)]\nmod inline {\n    fn t() {}\n}\nfn d() {}\n";
    let (prod, modules) = production(text);
    assert_eq!(
        prod,
        "fn a() {}\n\nfn b() { let _ = '}'; }\n\nconst C: [u8; 2] = [1, 2];\n\nfn d() {}\n"
    );
    assert_eq!(modules, vec!["tests".to_string()]);
}

/// A test module written as its own file is test code exactly as an inline one
/// is: the scan of the package's own tree lists none of them.
#[test]
fn an_out_of_line_test_module_is_not_production() {
    let src = common::repo_root().join("crates/delvec/src");
    let files = common::source_scan::production_sources(&src);
    let listed: Vec<&str> = files.iter().map(|(r, _)| r.as_str()).collect();
    for test_file in [
        "compiler/nav/world/tests.rs",
        "compiler/nav/route/tests.rs",
        "compiler/nav/testkit.rs",
    ] {
        assert!(
            src.join(test_file).is_file(),
            "{test_file} exists, so this assertion binds"
        );
        assert!(
            !listed.contains(&test_file),
            "{test_file} is a `#[cfg(test)]` module, not production"
        );
    }
    assert!(listed.contains(&"compiler/nav/world/mod.rs"));
}

/// spec-0113 A9: **every reader that floods a private relation instead of the
/// reach graph, enumerated** — every production call of the cell relation
/// `moves_of` and of the walk relation's floods (`walk_region`,
/// `walk_region_rooted`, `swim_region`). A route proof walks on cue and reads the walk
/// relation (§4.5); a mob's moves are not a player's (§4.6); every other
/// "where can a body be" question reads the graph. A new call reds this test
/// until it is listed here, with its reason at the call site.
/// The question a reader that keeps off the reach graph answers instead —
/// each one a question that is not "can the player's body reach this cell".
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Question {
    /// The route the bot is driven along on cue: a leg the critical path
    /// performs, or one the harness walks (§4.5).
    BotRoute,
    /// Whether one move is the walk relation's, or the relation's own
    /// definition and a mob's moves over it (§4.6).
    StepLegality,
}

#[test]
fn the_graph_declines_are_enumerated() {
    let src = common::repo_root().join("crates/delvec/src");
    let files = common::source_scan::production_sources(&src);
    let mut found: Vec<(String, &str, usize)> = Vec::new();
    for (rel, prod) in &files {
        for pat in [
            "moves_of(",
            ".walk_region(",
            ".walk_region_rooted(",
            ".swim_region(",
        ] {
            let n = prod.matches(pat).count();
            if n > 0 {
                found.push((rel.clone(), pat, n));
            }
        }
    }
    found.sort();
    // (file under `src/`, the call, how many production sites) — each with
    // the question that keeps it off the graph.
    const EXPECTED: &[(&str, &str, usize, Question)] = &[
        // The bot's own route. `DW0937`: the critical path performs the
        // strike, so the question is whether the party walks on cue to a cell
        // it strikes from (§4.5); and the bot's spared stand beside it, a cell
        // the bot is walked to on cue.
        (
            "compiler/emit/proofs.rs",
            ".walk_region(",
            2,
            Question::BotRoute,
        ),
        // The bot's own route. `DW0920`: the fight is a `kill` the critical
        // path performs, so the question is whether the party, walked on cue
        // to where the wave is seated, gets its feet wet there.
        ("compiler/engage.rs", ".walk_region(", 1, Question::BotRoute),
        // The bot's own route. `holders::stance_walk`: the stance a holder
        // `collect` is taken from (spec-0111 §5.2) and an area `interact` is
        // clicked from (`nav::area`), where the critical path's leg ends and
        // the bot acts.
        (
            "compiler/holders.rs",
            ".walk_region_rooted(",
            1,
            Question::BotRoute,
        ),
        // A single step's legality. `DW1041`'s `not a jump`: whether the
        // route relation already holds the edge a declared jump adds
        // (§5.2), which the launch set never answers.
        (
            "compiler/nav/jump.rs",
            ".walk_region(",
            1,
            Question::StepLegality,
        ),
        // The bot's own route. The recovery stake's way home
        // (`reachable_under_every_quest_state` and `seat_reach`, whose one
        // reader is `compiler/stake.rs`): the route the party walks back on
        // cue to its stake.
        (
            "compiler/nav/route/region.rs",
            ".walk_region(",
            2,
            Question::BotRoute,
        ),
        // The bot's own route. Where a walked leg can go from its start
        // (`LegStart::region`), swimming where a write has since moved the
        // ground under the body: the one read of a leg's walk that a play's
        // stances (spec-0147 §5.2, §5.3: the cell an act is clicked from, the
        // cell of a `go`'s box, the cell a `mount` boards from) and the act
        // stances of `nav/shot.rs` below take, each where the leg the route
        // proof judges ends and the body is walked on cue.
        (
            "compiler/nav/route/start.rs",
            ".swim_region(",
            1,
            Question::BotRoute,
        ),
        (
            "compiler/nav/route/start.rs",
            ".walk_region(",
            1,
            Question::BotRoute,
        ),
        // The bot's own route. A shot's stance (spec-0134 §2): the cell the
        // route proof's leg to the shot ends at and the bot looses from, so it
        // is a cell a leg's walk reaches from where the party begins — from
        // the anchors only for a campaign with no start. And a `when` step's
        // stance (spec-0145 §5.2): the cell of its box the bot is walked to
        // on cue and waits on, read from the walk of the leg the route proof
        // walks to the step, in that leg's gate state, or from the same walk
        // from the start where that leg gives none. And a block a `when` step
        // sets (spec-0148 §7.2): the stance the bot is walked to and acts
        // from. Two reads here: the one walk from the start (`start_walk`),
        // and the walk from every cell the path stands the party in, a domain
        // an act at a block is chosen in (`ActDomain`); the walk of the leg
        // into the step is `LegStart::region`'s.
        (
            "compiler/nav/shot.rs",
            ".walk_region(",
            2,
            Question::BotRoute,
        ),
        (
            "compiler/nav/shot.rs",
            ".walk_region_rooted(",
            1,
            Question::BotRoute,
        ),
        // The bot's own route. `DW0327`: the party is walked to cover on the
        // stealth beat's sneak leg, and `DW0355` times that same walk (§4.5),
        // so the pair reads one relation.
        (
            "compiler/nav/stealth.rs",
            ".walk_region(",
            1,
            Question::BotRoute,
        ),
        // The bot's own route. `DW1098` (spec-0135 §4): whether the cell a
        // rider leaves at is ground the party walks — the bot is walked on cue
        // from a ride step's `leave`. A rider who could only fall back in is
        // refused: the conservative half of the reach graph's answer. Asked
        // once, by `judge_plan_vehicles`, for both doors that judge the class.
        (
            "compiler/nav/vehicle.rs",
            ".walk_region_rooted(",
            1,
            Question::BotRoute,
        ),
        // A single step's legality: the cell relation's definition, and a
        // mob's movement over it (§4.6).
        (
            "compiler/nav/world/body.rs",
            "moves_of(",
            2,
            Question::StepLegality,
        ),
        // A single step's legality: the reach graph's own cheap edges, taken
        // before it flies.
        (
            "compiler/nav/world/reach.rs",
            "moves_of(",
            1,
            Question::StepLegality,
        ),
        // The bot's own route. A collapsed press made from another cell than
        // the end of the leg into it (spec-0150 §3, `perform::Ctx::resolve`):
        // the stance the click question finds over the walk of that leg's
        // world from its end, where the bot is walked on cue; and a rest's
        // press (`perform::Ctx::rest_press`), its stance found over the walk
        // from where the step before it is made.
        (
            "compiler/plan/path/perform.rs",
            ".walk_region(",
            2,
            Question::BotRoute,
        ),
        // The bot's own route. A stake's way home, from a seat that is not the
        // entry: the route the party walks back on cue, the domain read by the
        // same relation.
        ("compiler/stake.rs", ".walk_region(", 1, Question::BotRoute),
    ];
    let expected: Vec<(String, &str, usize)> = EXPECTED
        .iter()
        .map(|(f, p, n, _)| ((*f).to_string(), *p, *n))
        .collect();
    let of = |q: Question| {
        EXPECTED
            .iter()
            .filter(|e| e.3 == q)
            .map(|e| e.2)
            .sum::<usize>()
    };
    eprintln!(
        "graph declines: {} production site(s) off the reach graph, {} on the bot's own route, \
         {} a single step's legality",
        EXPECTED.iter().map(|e| e.2).sum::<usize>(),
        of(Question::BotRoute),
        of(Question::StepLegality)
    );
    assert_eq!(
        found,
        expected,
        "a production reader floods the cell or walk relation somewhere this list does not \
         name. If its question is where a body can be, it reads the reach graph \
         (`World::body_reach`); if it walks on cue or moves a mob, say so at the call site and \
         add it here ({} source file(s) examined)",
        files.len()
    );
}
