//! NPCs: the planned NPC and its dialogue options.

use super::*;

/// A dialogue plan for one NPC.
#[derive(Clone, serde::Serialize)]
pub struct NpcPlan {
    /// NPC id.
    pub npc_id: String,
    /// Sanitized local name (`keeper`).
    pub safe: String,
    /// The trigger objective (`dw.dlg_<npc>`).
    pub trigger_objective: String,
    /// Entity tag on the interaction entity (`dw_npc_<npc>`).
    pub tag: String,
    /// Root dialogue node id.
    pub root: String,
    /// Options in a stable order, each with its trigger value.
    pub options: Vec<OptionPlan>,
}

/// One dialogue option and the `/trigger` value it fires.
#[derive(Clone, serde::Serialize)]
pub struct OptionPlan {
    /// Trigger value (`/trigger dw.dlg_<npc> set <n>`), 1-based across the NPC.
    pub n: i32,
    /// The node this option belongs to.
    pub node_id: String,
    /// Button label.
    pub label: String,
    /// The button's hover tooltip (DSL v0.8) — the full line the label captions.
    /// `None` emits no `tooltip` key at all, so a campaign that authors none is
    /// byte-identical to a pre-0.8 build.
    pub tooltip: Option<String>,
    /// Navigation target node, if any.
    pub next: Option<String>,
    /// Objectives this option completes.
    pub completes: Vec<String>,
    /// Flags this option sets when chosen (DSL v0.4 dialogue `set-flag`).
    pub sets_flags: Vec<String>,
    /// Flags that must be set for this option to be shown (DSL v0.4). The
    /// option's gate read to act ([`ActTerms`]), so the flags of every
    /// condition it leans on are here with its own.
    pub requires_flags: Vec<String>,
    /// Flags whose being set HIDES this option (DSL v0.6 negative gate).
    pub forbids_flags: Vec<String>,
    /// Numeric gate terms (DSL v0.10, spec-0031): the option is shown only while
    /// every comparison holds.
    pub requires_state: Vec<delvewright_dsl::StateCompare>,
    /// Conditions the option requires and does not lean on (spec-0145 §5.1),
    /// by id: each one more `if score … matches 1` on the condition's holder
    /// in the mask, and a term no template drives.
    pub unleaned: Vec<String>,
    /// World-time cuts this option fires (DSL v0.5 dialogue `set-time`), in order.
    pub sets_time: Vec<delvewright_dsl::WorldTime>,
    /// Weather cuts this option fires (DSL v0.5 dialogue `set-weather`), in order.
    pub sets_weather: Vec<delvewright_dsl::WorldWeather>,
    /// Checkpoints this option sets (DSL v0.6 dialogue `set-checkpoint`), each
    /// `(anchor, on_respawn)`, in order.
    pub sets_checkpoints: Vec<(String, Vec<QuestEffect>)>,
    /// Deferred NPCs this option summons (DSL v0.6 dialogue `spawn-npc`), in order.
    pub spawns_npcs: Vec<String>,
}

impl NpcPlan {
    /// **The buttons a player presses to go from node `from` to node `to`**:
    /// the trigger values of the options whose `next` leads there, in order,
    /// along the shortest such walk (the first-declared option wins a tie).
    /// Only options drawn under `flags` are walked (every `requires_flags`
    /// held, no `forbids_flags` held). `Some(vec![])` when `from` is `to`;
    /// `None` when no drawn walk reaches it.
    pub fn hops(&self, from: &str, to: &str, flags: &BTreeSet<String>) -> Option<Vec<i32>> {
        let mut came: BTreeMap<&str, (&str, i32)> = BTreeMap::new();
        let mut queue: std::collections::VecDeque<&str> = std::collections::VecDeque::new();
        queue.push_back(from);
        let mut seen: BTreeSet<&str> = BTreeSet::from([from]);
        while let Some(node) = queue.pop_front() {
            if node == to {
                let mut out = Vec::new();
                let mut at = node;
                while let Some(&(prev, n)) = came.get(at) {
                    out.push(n);
                    at = prev;
                }
                out.reverse();
                return Some(out);
            }
            for o in self.options.iter().filter(|o| o.node_id == node) {
                let drawn = o.requires_flags.iter().all(|f| flags.contains(f))
                    && !o.forbids_flags.iter().any(|f| flags.contains(f));
                if !drawn {
                    continue;
                }
                if let Some(next) = o.next.as_deref()
                    && seen.insert(next)
                {
                    came.insert(next, (node, o.n));
                    queue.push_back(next);
                }
            }
        }
        None
    }
}

impl<'a> Plan<'a> {
    /// The area an NPC or quest belongs to.
    pub fn npc_area(&self, npc_id: &str) -> Option<&str> {
        self.campaign
            .npcs
            .content
            .npcs
            .iter()
            .find(|n| n.id.as_str() == npc_id)
            .map(|n| n.area.as_str())
    }
}

pub(super) fn plan_npc(campaign: &Campaign, npc: &Npc, tree: &NpcDialogue) -> NpcPlan {
    let safe = safe_local(npc.id.as_str());
    let mut options = Vec::new();
    let mut n = 0;
    for node in &tree.nodes {
        for opt in &node.options {
            n += 1;
            let mut completes = Vec::new();
            let mut sets_flags = Vec::new();
            let mut sets_time = Vec::new();
            let mut sets_weather = Vec::new();
            let mut sets_checkpoints = Vec::new();
            let mut spawns_npcs = Vec::new();
            for e in &opt.effects {
                match e {
                    DialogueEffect::CompleteObjective { objective } => {
                        completes.push(objective.as_str().to_string());
                    }
                    DialogueEffect::SetFlag { flag } => {
                        sets_flags.push(flag.as_str().to_string());
                    }
                    DialogueEffect::SetTime { time } => sets_time.push(*time),
                    DialogueEffect::SetWeather { weather } => sets_weather.push(*weather),
                    DialogueEffect::SetCheckpoint { anchor, on_respawn } => {
                        sets_checkpoints.push((anchor.as_str().to_string(), on_respawn.clone()));
                    }
                    DialogueEffect::SpawnNpc { npc } => {
                        spawns_npcs.push(npc.as_str().to_string());
                    }
                    // spec-0137: emitted from the option's own effect, which
                    // the one numbering knows by identity.
                    DialogueEffect::RecordOutcome { .. } => {}
                }
            }
            let act = ActTerms::of(campaign, opt.gate());
            options.push(OptionPlan {
                n,
                node_id: node.id.as_str().to_string(),
                label: opt.label.clone(),
                tooltip: opt.tooltip.clone(),
                next: opt
                    .next
                    .as_ref()
                    .map(|d: &DialogueId| d.as_str().to_string()),
                completes,
                sets_flags,
                requires_flags: act.requires_flags,
                forbids_flags: act.forbids_flags,
                requires_state: act.requires_state,
                unleaned: act.unleaned,
                sets_time,
                sets_weather,
                sets_checkpoints,
                spawns_npcs,
            });
        }
    }
    NpcPlan {
        npc_id: npc.id.as_str().to_string(),
        trigger_objective: dlg_trigger(npc.id.as_str()),
        tag: format!("dw_npc_{safe}"),
        root: tree.root.as_str().to_string(),
        safe,
        options,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn opt(n: i32, node: &str, next: Option<&str>, requires: &[&str]) -> OptionPlan {
        OptionPlan {
            n,
            node_id: node.into(),
            label: String::new(),
            tooltip: None,
            next: next.map(Into::into),
            completes: Vec::new(),
            sets_flags: Vec::new(),
            requires_flags: requires.iter().map(|f| (*f).to_string()).collect(),
            forbids_flags: Vec::new(),
            requires_state: Vec::new(),
            unleaned: Vec::new(),
            sets_time: Vec::new(),
            sets_weather: Vec::new(),
            sets_checkpoints: Vec::new(),
            spawns_npcs: Vec::new(),
        }
    }

    /// root —1→ a —3→ b, root —2→ b only once `flag/x` is set; b offers 4.
    fn npc() -> NpcPlan {
        NpcPlan {
            npc_id: "npc/m".into(),
            safe: "m".into(),
            trigger_objective: "dw.dlg_m".into(),
            tag: "dw_npc_m".into(),
            root: "root".into(),
            options: vec![
                opt(1, "root", Some("a"), &[]),
                opt(2, "root", Some("b"), &["flag/x"]),
                opt(3, "a", Some("b"), &[]),
                opt(4, "b", None, &[]),
            ],
        }
    }

    #[test]
    fn the_walk_to_a_node_is_the_shortest_chain_of_buttons_drawn() {
        let none = BTreeSet::new();
        let x = BTreeSet::from(["flag/x".to_string()]);
        assert_eq!(npc().hops("root", "root", &none), Some(vec![]));
        assert_eq!(npc().hops("root", "b", &none), Some(vec![1, 3]));
        // The gated shortcut is drawn only once its flag holds.
        assert_eq!(npc().hops("root", "b", &x), Some(vec![2]));
        assert_eq!(npc().hops("b", "root", &none), None);
    }
}
