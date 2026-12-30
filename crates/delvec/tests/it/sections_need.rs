//! The section store's stated need, measured from outside: what the walks of
//! a whole process leave it at, read from the line a build prints.

use delvec::compiler::sections::SectionMap;

fn xorshift(seed: &mut u64) -> u64 {
    *seed ^= *seed << 13;
    *seed ^= *seed >> 7;
    *seed ^= *seed << 17;
    *seed
}

/// **A walk's need settles at its working set** (ADR-0037 §1): threads
/// that read a store at random, a part of it and then a larger one, leave
/// the need no higher than twice what the largest part takes. The need is the
/// process's, so the walk runs in a process of its own: this test again,
/// with a variable set.
#[test]
fn a_need_settles_at_the_walks_working_set() {
    const ALONE: &str = "DELVEC_TEST_NEED_ALONE";
    if std::env::var_os(ALONE).is_none() {
        let out = std::process::Command::new(std::env::current_exe().expect("this test"))
            .args([
                "--exact",
                "sections_need::a_need_settles_at_the_walks_working_set",
                "--nocapture",
            ])
            .env(ALONE, "1")
            .output()
            .expect("the test runs itself");
        let said = String::from_utf8_lossy(&out.stderr);
        assert!(out.status.success(), "{said}");
        assert!(
            said.contains("need alone: "),
            "the walk was not run: {said}"
        );
        eprintln!("{said}");
        return;
    }
    // The parts, in arrays: each past what the need holds when it starts,
    // by less than twice, so its reads are found thrashing.
    let parts = [80i32, 160, 320];
    let n = 320i32;
    let mut s: SectionMap<u32> = SectionMap::new();
    for k in 0..n {
        s.insert([k * 16, 0, 0], 1);
    }
    // Arrays another walk made and left: what caps the need is past what
    // this walk uses, so the need settles by the walk's own reads.
    let mut left: SectionMap<u32> = SectionMap::new();
    for k in 0..4 * n {
        left.insert([k * 16, 0, 0], 1);
    }
    let s = &s;
    for part in parts {
        std::thread::scope(|t| {
            for w in 0..16u64 {
                t.spawn(move || {
                    let mut seed = 0x1234_5678_9abc_def1u64 ^ (w << 32);
                    for _ in 0..4_000 {
                        let k = (xorshift(&mut seed) % part as u64) as i32;
                        assert_eq!(s.get(&[k * 16, 0, 0]), Some(&1));
                    }
                });
            }
        });
    }
    // One byte a cell of a 16 x 16 x 16 section.
    let takes = n as u64 * 4096;
    let said = delvec::compiler::sections::report().expect("a store held a section");
    let (_, raised) = said.split_once("need raised ").expect("the need, stated");
    let mut figures = raised
        .split(|c: char| !c.is_ascii_digit())
        .filter(|f| !f.is_empty())
        .map(|f| f.parse::<u64>().expect("a figure"));
    let (times, need) = (
        figures.next().expect("times"),
        figures.next().expect("bytes"),
    );
    eprintln!("need alone: raised {times} time(s) to {need} byte(s) for a walk over {takes}");
    assert!(
        times > 0,
        "the walk was never short: the case binds nothing"
    );
    assert!(
        need <= 2 * takes,
        "a walk over {takes} byte(s) raised the need to {need}"
    );
    drop(left);
}
