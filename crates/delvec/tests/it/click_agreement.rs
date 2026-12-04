//! **Every consumer of the click question agrees with `compiler::click`**
//! (spec-0147 §5.3, `CLAUDE.md` *One question, one implementation*).
//!
//! What a click from a stance meets first is answered by `click::meets`; the
//! press proofs that read no body or box ask it over a scene that holds only
//! the world. Each consumer is asked the same generated cases — worlds with
//! pillars, ledges and walls, boxes of every size a body, a press or an area
//! is, eyes on foot and at a seat — and each answer is compared with
//! `click::meets` over [`Scene::new`]: red on any difference. The cases are
//! drawn from a fixed-seed generator, so a red is reproducible (ADR-0006).

use std::collections::BTreeSet;

use delvec::compiler::click::{self, Eye, Input, Scene, Target, Thing};
use delvec::compiler::crosshair::{BLOCK_INTERACTION_REACH, INTERACTION_REACH};
use delvec::compiler::nav::{self, BodyBox, World};

/// A fixed-seed linear congruential generator: the cases, not a measurement.
struct Lcg(u64);

impl Lcg {
    fn next(&mut self) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        self.0 >> 33
    }
    fn below(&mut self, n: u64) -> i32 {
        (self.next() % n) as i32
    }
    fn unit(&mut self) -> f64 {
        (self.next() % 1000) as f64 / 1000.0
    }
}

/// A 12 x 12 floor at y=64 under a ceiling at y=68, with pillars (one to three
/// high), raised floor cells and one wall segment, drawn from `g`.
fn world(g: &mut Lcg) -> World {
    World::from_solid_cells(cells(g))
}

/// The solid cells of [`world`].
fn cells(g: &mut Lcg) -> BTreeSet<[i32; 3]> {
    let mut solid: BTreeSet<[i32; 3]> = BTreeSet::new();
    for x in 0..12 {
        for z in 0..12 {
            solid.insert([x, 64, z]);
            solid.insert([x, 68, z]);
        }
    }
    for _ in 0..g.below(7) + 3 {
        let (x, z, h) = (g.below(12), g.below(12), g.below(3) + 1);
        for y in 65..65 + h {
            solid.insert([x, y, z]);
        }
    }
    for _ in 0..g.below(4) {
        solid.insert([g.below(12), 65, g.below(12)]);
    }
    let (wx, wz, len) = (g.below(12), g.below(12), g.below(6) + 2);
    for i in 0..len {
        for y in 65..67 {
            if g.below(2) == 0 {
                solid.insert([wx, y, (wz + i).min(11)]);
            } else {
                solid.insert([(wx + i).min(11), y, wz]);
            }
        }
    }
    solid
}

/// A box of a size a body, a press box or a block is, standing somewhere in
/// the hall.
fn a_box(g: &mut Lcg) -> BodyBox {
    let sizes = [
        (0.6, 1.8),
        (1.0, 2.0),
        (0.52, 0.395),
        (1.02, 1.02),
        (1.4, 0.9),
        (1.0, 1.0),
    ];
    let (w, h) = sizes[g.below(sizes.len() as u64) as usize];
    let (x, y, z) = (g.below(12), 65 + g.below(2), g.below(12));
    let [x, y, z] = [x, y, z].map(f64::from);
    BodyBox {
        lo: [x + 0.5 - w / 2.0, y, z + 0.5 - w / 2.0],
        hi: [x + 0.5 + w / 2.0, y + h, z + 0.5 + w / 2.0],
    }
}

/// An entity target over `bx` (picked at the entity reach).
fn entity(bx: BodyBox) -> Target {
    Target {
        thing: Thing::Body("body/case".to_string()),
        bx,
        pressed: None,
    }
}

const CASES: u64 = 200;

#[test]
fn every_stance_consumer_agrees_with_the_click_question() {
    let mut g = Lcg(0x5eed_0147);
    let (mut asked, mut met) = (0usize, 0usize);
    for _ in 0..CASES {
        let w = world(&mut g);
        let walk = w.walk_region(&[[0, 65, 0], [11, 65, 11], [6, 65, 6]]);
        let bx = a_box(&mut g);
        let empty = Scene::new(&w);
        let target = entity(bx);
        let stances: BTreeSet<[i32; 3]> = nav::interaction_stances(&w, &bx, &walk)
            .into_iter()
            .collect();
        let stance_cells: BTreeSet<[i32; 3]> = nav::stance_cells(&w, &bx, INTERACTION_REACH, &walk)
            .into_iter()
            .collect();
        assert_eq!(
            stances, stance_cells,
            "interaction_stances is stance_cells at the entity reach"
        );
        let block_stances: BTreeSet<[i32; 3]> =
            nav::stance_cells(&w, &bx, BLOCK_INTERACTION_REACH, &walk)
                .into_iter()
                .collect();
        for c in &walk {
            if !w.is_standable(*c) {
                continue;
            }
            asked += 1;
            let v = click::meets(&empty, Eye::Foot(*c), &target, Input::Use);
            met += usize::from(v.meets());
            assert_eq!(
                stances.contains(c),
                v.meets(),
                "interaction_stances and click::meets disagree at {c:?} on {bx:?}: {v:?}"
            );
            assert_eq!(
                stances.contains(c),
                click::reaches(&w, Eye::Foot(*c), &bx, INTERACTION_REACH),
                "interaction_stances and click::reaches disagree at {c:?}"
            );
            let blockish = Target {
                thing: Thing::Block([0, 0, 0]),
                bx,
                pressed: None,
            };
            assert_eq!(
                block_stances.contains(c),
                click::meets(&empty, Eye::Foot(*c), &blockish, Input::Strike).meets(),
                "stance_cells at the block reach and click::meets disagree at {c:?}"
            );
        }
        // The body-answer reach is the stance question less the body's cells.
        let body_reach: BTreeSet<[i32; 3]> = delvec::compiler::bodies::reach_cells(&w, &bx, &walk)
            .into_iter()
            .collect();
        assert!(body_reach.is_subset(&stances));
        // `click::stance` over the empty scene finds a stance exactly when one
        // outside the box's own cells exists, and it is one of them.
        let own: BTreeSet<[i32; 3]> = bx.cells().into_iter().collect();
        let outside: BTreeSet<[i32; 3]> = stances.difference(&own).copied().collect();
        match click::stance(&empty, &target, Input::Use, &walk, [6, 65, 6]) {
            Ok(s) => assert!(outside.contains(&s.stance), "{s:?} not among {outside:?}"),
            Err(e) => assert!(
                outside.is_empty(),
                "no stance found among {outside:?}: {e:?}"
            ),
        }
    }
    assert!(
        asked > 0 && met > 0 && met < asked,
        "{met} of {asked}: the cases bind both ways"
    );
    eprintln!("click agreement (stances): {CASES} worlds, {asked} stance(s) asked, {met} meet");
}

#[test]
fn a_riders_act_agrees_with_the_click_question() {
    let mut g = Lcg(0x5eed_0135);
    let (mut asked, mut met) = (0usize, 0usize);
    for _ in 0..CASES {
        let w = world(&mut g);
        let bx = a_box(&mut g);
        let empty = Scene::new(&w);
        for _ in 0..20 {
            let eye = [
                f64::from(g.below(12)) + g.unit(),
                65.0 + 2.5 * g.unit(),
                f64::from(g.below(12)) + g.unit(),
            ];
            for (reach, thing) in [
                (INTERACTION_REACH, Thing::Body("b".into())),
                (BLOCK_INTERACTION_REACH, Thing::Block([0, 0, 0])),
            ] {
                asked += 1;
                let rider = nav::vehicle::eye_acts_on(&w, eye, &bx, reach);
                let v = click::meets(
                    &empty,
                    Eye::At(eye),
                    &Target {
                        thing,
                        bx,
                        pressed: None,
                    },
                    Input::Use,
                );
                met += usize::from(v.meets());
                assert_eq!(
                    rider,
                    v.meets(),
                    "eye_acts_on and click::meets disagree at {eye:?}"
                );
            }
        }
    }
    assert!(met > 0 && met < asked, "{met} of {asked}");
    eprintln!("click agreement (seat): {asked} eye(s) asked, {met} meet");
}

#[test]
fn an_area_click_agrees_with_the_click_question() {
    let mut g = Lcg(0x5eed_1143);
    let (mut found, mut none) = (0usize, 0usize);
    for case in 0..CASES {
        let mut solid = cells(&mut g);
        let (x, z) = (g.below(10), g.below(10));
        let region = ([x, 64, z], [x + g.below(2), 64, z + g.below(2)]);
        // Every third area is walled to the ceiling on every side: no click.
        if case % 3 == 0 {
            for rx in region.0[0] - 1..=region.1[0] + 1 {
                for rz in region.0[2] - 1..=region.1[2] + 1 {
                    let inside = (region.0[0]..=region.1[0]).contains(&rx)
                        && (region.0[2]..=region.1[2]).contains(&rz);
                    if !inside {
                        for y in 65..68 {
                            solid.insert([rx, y, rz]);
                        }
                    }
                }
            }
        }
        let w = World::from_solid_cells(solid);
        let walk = w.walk_region(&[[0, 65, 0], [11, 65, 11], [6, 65, 6]]);
        let empty = Scene::new(&w);
        let eye = |c: [i32; 3]| Eye::Foot(c).point(&w);
        match nav::area_click(&w, &walk, region, [x, 64, z]) {
            Some(c) => {
                found += 1;
                let cell = entity(BodyBox::block(c.cell));
                assert!(
                    click::meets(&empty, Eye::At(eye(c.stance)), &cell, Input::Use).meets(),
                    "area_click's {c:?} is not a click the question meets"
                );
            }
            None => {
                none += 1;
                // No walk cell outside the area's columns clicks a top cell.
                for s in &walk {
                    let in_columns = (region.0[0]..=region.1[0]).contains(&s[0])
                        && (region.0[2]..=region.1[2]).contains(&s[2]);
                    if in_columns || !w.is_standable(*s) {
                        continue;
                    }
                    for tx in region.0[0]..=region.1[0] {
                        for tz in region.0[2]..=region.1[2] {
                            let top = entity(BodyBox::block([tx, 64, tz]));
                            assert!(
                                !click::meets(&empty, Eye::At(eye(*s)), &top, Input::Use).meets(),
                                "area_click found nothing, but {s:?} clicks [{tx}, 64, {tz}]"
                            );
                        }
                    }
                }
            }
        }
    }
    assert!(found > 0 && none > 0, "{found} found, {none} none");
    eprintln!("click agreement (area): {CASES} areas, {found} with a click, {none} with none");
}

/// **Every consumer of where a use takes effect agrees with the one rule**
/// (spec-0150 §2.1): the face table `blockshape::press_faces` read from the
/// pinned jar. The click question aims a use on a block ([`Target::pressed`])
/// — the stance search, the export's landing point and face
/// ([`click::lands_on`]), a play's act and a rest's press all ask it — and
/// each answer is held to the table: a click it meets lands, on the block's
/// own outline, on a face the table takes at a height it takes. The other
/// way round, a click it calls [`click::Verdict::NoFace`] is one for which
/// no point of a taking face, sampled on a quarters grid, is the first point of the
/// outline a clear ray meets within reach. Cases over every bell state, a
/// lever, a button and a chiseled bookshelf, from eyes on a fixed-seed walk.
#[test]
fn every_press_consumer_agrees_with_the_face_rule() {
    use delvewright_dsl::blockshape::press_faces;
    const FACES: [&str; 6] = ["down", "up", "north", "south", "west", "east"];
    let mut states: Vec<String> = Vec::new();
    for att in ["floor", "ceiling", "single_wall", "double_wall"] {
        for f in ["north", "south", "east", "west"] {
            states.push(format!("minecraft:bell[attachment={att},facing={f}]"));
        }
    }
    states.push("minecraft:lever[face=floor,facing=north,powered=false]".into());
    states.push("minecraft:oak_button[face=wall,facing=south,powered=false]".into());
    states.push("minecraft:chiseled_bookshelf[facing=east]".into());
    let mut g = Lcg(0x0150_face);
    let (mut asked, mut met, mut none) = (0usize, 0usize, 0usize);
    for state in &states {
        let takes = press_faces(state);
        for _ in 0..6 {
            let mut solid = cells(&mut g);
            let cell = [g.below(8) + 2, 65 + g.below(2), g.below(8) + 2];
            solid.remove(&cell);
            let w = World::from_solid_cells(solid);
            let target = Target::pressed(cell, state);
            let boxes = target.pressed.as_ref().unwrap().boxes.clone();
            for dx in -3..=3 {
                for dz in -3..=3 {
                    let stand = [cell[0] + dx, 65, cell[2] + dz];
                    if stand == cell || !w.is_standable(stand) {
                        continue;
                    }
                    let eye = Eye::Foot(stand);
                    let v = click::meets(&Scene::new(&w), eye, &target, Input::Use);
                    asked += 1;
                    match v {
                        click::Verdict::Meets { aim } => {
                            met += 1;
                            let (p, face) =
                                click::lands_on(&w, eye, &target, aim).expect("it lands");
                            let fi = FACES.iter().position(|f| *f == face).unwrap();
                            assert!(
                                takes.takes(fi, p[1] - f64::from(cell[1])),
                                "{state} from {stand:?}: lands on {face} at {p:?}, which the game does not take"
                            );
                            assert!(
                                boxes.iter().any(|b| (0..3)
                                    .all(|i| p[i] >= b.lo[i] - 1e-9 && p[i] <= b.hi[i] + 1e-9)),
                                "{state} from {stand:?}: {p:?} is off its outline"
                            );
                        }
                        click::Verdict::NoFace => {
                            none += 1;
                            let e = eye.point(&w);
                            for b in &boxes {
                                for k in 1..4 {
                                    for l in 1..4 {
                                        for (fi, face) in FACES.iter().enumerate() {
                                            let axis = [1, 1, 2, 2, 0, 0][fi];
                                            let plane =
                                                if fi % 2 == 1 { b.hi[axis] } else { b.lo[axis] };
                                            // The face as the rule admits it: cut at
                                            // the height a hit must not be above.
                                            let (mut lo, mut hi) = (b.lo, b.hi);
                                            if let (Some(c), true) = (takes.below, axis != 1) {
                                                hi[1] = hi[1].min(f64::from(cell[1]) + c);
                                            }
                                            if hi[1] < lo[1] {
                                                continue;
                                            }
                                            lo[axis] = plane;
                                            let others: Vec<usize> =
                                                (0..3).filter(|i| *i != axis).collect();
                                            let mut q = [0.0; 3];
                                            q[axis] = plane;
                                            q[others[0]] = lo[others[0]]
                                                + (hi[others[0]] - lo[others[0]]) * f64::from(k)
                                                    / 4.0;
                                            q[others[1]] = lo[others[1]]
                                                + (hi[others[1]] - lo[others[1]]) * f64::from(l)
                                                    / 4.0;
                                            if !takes.takes(fi, q[1] - f64::from(cell[1])) {
                                                continue;
                                            }
                                            let Some((p, f)) = click::lands_on(&w, eye, &target, q)
                                            else {
                                                continue;
                                            };
                                            let d = ((p[0] - e[0]).powi(2)
                                                + (p[1] - e[1]).powi(2)
                                                + (p[2] - e[2]).powi(2))
                                            .sqrt();
                                            let first = f == *face
                                                && (0..3).all(|i| (p[i] - q[i]).abs() < 1e-6)
                                                && d <= BLOCK_INTERACTION_REACH;
                                            let seen = click::reaches(
                                                &w,
                                                eye,
                                                &BodyBox { lo: q, hi: q },
                                                BLOCK_INTERACTION_REACH,
                                            );
                                            assert!(
                                                !(first && seen),
                                                "{state} from {stand:?}: NoFace, and {q:?} on its {face} face is met first in sight"
                                            );
                                        }
                                    }
                                }
                            }
                        }
                        _ => {}
                    }
                }
            }
        }
    }
    println!(
        "press-face agreement: {asked} click(s) asked over {} state(s), {met} meeting a taking face, {none} with none",
        states.len()
    );
    assert!(
        met > 0 && none > 0,
        "both answers bound: {met} met, {none} with none"
    );
}

/// **A `collect` got by a use on a body is made where the click question
/// makes it** (`DW0426`): the stance the route proof walks the collect's leg
/// to ([`nav::gathered_stance`]) is a cell from which `click::meets` meets the
/// body — the question the export asks of the press from the leg's end — and
/// where it finds none, no standable cell of the walk outside the body's own
/// cells meets it. Cases: the hall's worlds, with a pond of one or two
/// courses cut under a body of an axolotl's size (0.75 x 0.42) and the floor
/// raised round it, the collect's anchor at the body's own cell.
#[test]
fn a_gathered_stance_agrees_with_the_click_question() {
    let mut g = Lcg(0x5eed_0426);
    let (mut found, mut none, mut asked) = (0usize, 0usize, 0usize);
    for _ in 0..CASES {
        let mut solid = cells(&mut g);
        // The body's cell, and a bank raised round it `high` courses, with
        // a pond of `r` cells each way cut into it at the body's level.
        let (bx_, bz) = (g.below(8) + 2, g.below(8) + 2);
        let high = g.below(3);
        let r = g.below(3);
        for x in bx_ - r - 1..=bx_ + r + 1 {
            for z in bz - r - 1..=bz + r + 1 {
                let pond = (x - bx_).abs() <= r && (z - bz).abs() <= r;
                for y in 65..65 + high {
                    if !pond && (0..12).contains(&x) && (0..12).contains(&z) {
                        solid.insert([x, y, z]);
                    }
                }
            }
        }
        for y in 65..68 {
            solid.remove(&[bx_, y, bz]);
        }
        let w = World::from_solid_cells(solid);
        let walk = w.walk_region(&[[0, 65, 0], [11, 65, 11], [0, 65, 11], [11, 65, 0]]);
        let body = BodyBox {
            lo: [f64::from(bx_) + 0.125, 65.0, f64::from(bz) + 0.125],
            hi: [f64::from(bx_) + 0.875, 65.42, f64::from(bz) + 0.875],
        };
        let target = entity(body);
        let empty = Scene::new(&w);
        let near = [bx_, 65, bz];
        match nav::gathered_stance(&w, &walk, &target, near) {
            Some(s) => {
                found += 1;
                asked += 1;
                assert!(
                    click::meets(&empty, Eye::Foot(s), &target, Input::Use).meets(),
                    "the collect's stance {s:?} is not a click the question meets on {body:?}"
                );
                assert!(walk.contains(&s) && w.is_standable(s), "{s:?} is walked");
            }
            None => {
                none += 1;
                let own: BTreeSet<[i32; 3]> = body.cells().into_iter().collect();
                for c in &walk {
                    if own.contains(c) || !w.is_standable(*c) {
                        continue;
                    }
                    asked += 1;
                    assert!(
                        !click::meets(&empty, Eye::Foot(*c), &target, Input::Use).meets(),
                        "no collect stance, and {c:?} meets {body:?}"
                    );
                }
            }
        }
    }
    assert!(found > 0 && none > 0, "{found} found, {none} none");
    eprintln!(
        "click agreement (gathered): {CASES} bodies, {found} with a stance, {none} with none, \
         {asked} stance(s) asked"
    );
}
