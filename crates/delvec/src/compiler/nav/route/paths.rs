//! The exported paths with their proven routes, as a build keeps them
//! ([`ProvenPaths`]).
//!
//! A leg carries the runtime-region state it was proven under, and a campaign
//! that writes much of its world holds many cells in each. The legs of a path,
//! and the paths of a campaign's story worlds, share most of those states: what
//! is kept holds each state once and names it from every leg.

use crate::compiler::nav::route::LegRoute;
use crate::compiler::nav::route::region::RegionState;
use crate::compiler::plan::Step;
use std::sync::Arc;

/// One exported path: its slug, its steps and its proven routes.
pub type ProvenPath = (String, Vec<Step>, Vec<LegRoute>);

/// **Every exported path's steps and proven routes**, each region state held
/// once however many legs were proven under it, in memory and in the encoding.
#[derive(Clone, Default, serde::Serialize, serde::Deserialize)]
#[serde(from = "Tabled", into = "Tabled")]
pub struct ProvenPaths(Vec<ProvenPath>);

impl ProvenPaths {
    /// `paths`, their legs sharing every region state two of them hold alike.
    pub fn new(mut paths: Vec<ProvenPath>) -> Self {
        let mut states = States::default();
        for (_, _, legs) in &mut paths {
            for leg in legs {
                let k = states.at(&leg.region_state);
                leg.region_state = Arc::clone(&states.0[k]);
            }
        }
        ProvenPaths(paths)
    }
}

impl std::ops::Deref for ProvenPaths {
    type Target = [ProvenPath];

    fn deref(&self) -> &[ProvenPath] {
        &self.0
    }
}

/// The distinct region states met, in the order they were met.
#[derive(Default)]
struct States(Vec<Arc<RegionState>>);

impl States {
    /// Where `state` stands in the table, entered when no entry equals it.
    fn at(&mut self, state: &Arc<RegionState>) -> usize {
        self.0
            .iter()
            .position(|s| Arc::ptr_eq(s, state))
            .or_else(|| self.0.iter().position(|s| s == state))
            .unwrap_or_else(|| {
                self.0.push(Arc::clone(state));
                self.0.len() - 1
            })
    }
}

/// One path of a [`Tabled`]: its slug, its steps, and its legs, each beside the
/// place of its state in the table.
type TabledPath = (String, Vec<Step>, Vec<(usize, LegRoute)>);

/// [`ProvenPaths`] as it is encoded: the distinct states in the order the
/// legs meet them, and each leg holding the empty state beside the place of
/// its own in that table.
#[derive(serde::Serialize, serde::Deserialize)]
struct Tabled {
    states: Vec<Arc<RegionState>>,
    paths: Vec<TabledPath>,
}

impl From<ProvenPaths> for Tabled {
    fn from(p: ProvenPaths) -> Self {
        let mut states = States::default();
        let empty = Arc::new(RegionState::default());
        let paths =
            p.0.into_iter()
                .map(|(slug, steps, legs)| {
                    let legs = legs
                        .into_iter()
                        .map(|mut leg| {
                            let k = states.at(&leg.region_state);
                            leg.region_state = Arc::clone(&empty);
                            (k, leg)
                        })
                        .collect();
                    (slug, steps, legs)
                })
                .collect();
        Tabled {
            states: states.0,
            paths,
        }
    }
}

impl From<Tabled> for ProvenPaths {
    /// # Panics
    /// When a leg names a state the table does not hold: the encoding is not
    /// one this module wrote.
    fn from(t: Tabled) -> Self {
        let Tabled { states, paths } = t;
        ProvenPaths(
            paths
                .into_iter()
                .map(|(slug, steps, legs)| {
                    let legs = legs
                        .into_iter()
                        .map(|(k, mut leg)| {
                            leg.region_state = Arc::clone(&states[k]);
                            leg
                        })
                        .collect();
                    (slug, steps, legs)
                })
                .collect(),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn leg(to_step: usize, solid: &[[i32; 3]]) -> LegRoute {
        LegRoute {
            from: [0, 64, 0],
            to: [1, 64, 0],
            from_step: 0,
            to_step,
            cells: vec![[0, 64, 0], [1, 64, 0]],
            use_gates: Vec::new(),
            climbs: Vec::new(),
            water: Vec::new(),
            hops: Vec::new(),
            held: false,
            region_state: Arc::new(RegionState {
                solid: solid.iter().copied().collect(),
                ..RegionState::default()
            }),
        }
    }

    /// The wall three legs of two paths were proven under is encoded once and
    /// held once, before the encoding and after it; the leg proven under
    /// another state keeps its own.
    #[test]
    fn a_state_many_legs_share_is_kept_once() {
        let wall = [[7, 64, 7], [7, 65, 7]];
        let paths = || {
            vec![
                (
                    "critical-path".to_string(),
                    Vec::new(),
                    vec![leg(1, &wall), leg(2, &[[9, 64, 9]]), leg(3, &wall)],
                ),
                ("other".to_string(), Vec::new(), vec![leg(1, &wall)]),
            ]
        };
        let shared = |p: &ProvenPaths| {
            let at = |path: usize, l: usize| &p[path].2[l].region_state;
            assert!(Arc::ptr_eq(at(0, 0), at(0, 2)) && Arc::ptr_eq(at(0, 0), at(1, 0)));
            for (path, (_, _, legs)) in paths().iter().enumerate() {
                for (l, want) in legs.iter().enumerate() {
                    assert_eq!(*at(path, l), want.region_state, "path {path} leg {l}");
                    assert_eq!(p[path].2[l].to_step, want.to_step);
                }
            }
        };
        let kept = ProvenPaths::new(paths());
        shared(&kept);
        let text = serde_json::to_string(&kept).unwrap();
        assert_eq!(text.matches("[7,64,7]").count(), 1, "{text}");
        let back: ProvenPaths = serde_json::from_str(&text).unwrap();
        shared(&back);
        assert_eq!(serde_json::to_string(&back).unwrap(), text);
    }
}
