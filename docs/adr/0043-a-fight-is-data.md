# ADR-0043: A fight is data — one model of fighters, actions, gauges and hits, compiled to the pinned game, from which a heavy stamina-bound fighter and a fast cancelling one both come as configuration

- **Status**: Proposed
- **Date**: 2027-01-01
- **Source**: the requirement that configuration alone gives combat as different as a souls game's undead and a character-action hero, for players and enemies alike, on a vanilla client; the first duel against the mounted knight (content repository, branch `demo/mounted-knight`), in which trading blows won because a vanilla blow has no wind-up to interrupt and a vanilla shield has no cost; the readings and measurements of `docs/reference/action-combat-in-vanilla.md` (the **record** below).
- **Related**: ADR-0041 (what content may hold and what a proof reads), ADR-0015 as ADR-0041 §4.7 reads it (promotion), ADR-0003 (no mods where players are), ADR-0006 (determinism), spec-0082 and spec-0094 (the display assembly an enemy's body is), spec-0023 (what is proved of a fight today).
- **Standing**: a draft. Nothing here is built. It is finalised against what was built once the feel of §7's steps is approved, and does not enter `main` before that.

## Context

A vanilla fight has three properties an action game does not. A player's blow lands on the click, so nothing can interrupt it and two fighters who trade both land. A shield goes up almost at once, costs nothing and never tires. A player is faster and reaches further than anything that walks. The demo level answers each by hand, for one enemy, in a generator private to one campaign. The next campaigns — a souls-like castle, then connected chapters in which a character's gear and moves grow — need the same answers for every fighter, and need the other end of the range as well: a fighter that cancels, launches and juggles.

The question is therefore not what one boss does, but what the smallest description of *a fighter* is from which both ends follow, what of it the pinned game can carry, and where it lives under ADR-0041.

## 1. What the pinned game gives

The record holds every mechanism with its read site. The verdicts, in the words of a player:

| Capability | Verdict | Why |
|---|---|---|
| Telling inputs apart: seven movement flags, an attack click anywhere, a held and released use, direction + button, double taps | **as well as an action game**, one way of the connection late | an item component makes the client report every attack click, and the effect that receives it can test the flags in the same instant (record §1, measured) |
| Attack held or released; attacking while guarding | **impossible** | the client sends neither, and swallows attack clicks during a use |
| A blow with a wind-up, an active moment and a recovery | **works, at a cost** | the click is only a signal; the engine runs the blow. Time is counted in ticks of 50 ms, three frames of a 60 Hz game |
| The player's own swing, as seen | **as well as an action game** for the arm and the held weapon | the client plays the swing on the click with no delay, and its length is a number; twelve held poses exist besides |
| The player's own body doing anything else (a roll, a flip) | **impossible** | the client draws the player; a stand-in body trails its owner by a round trip |
| Dodge, lunge: the engine moving the player | **works, at a cost** | one vanilla effect does it smoothly, but it starts a round trip after the key: 50–100 ms near, 200–250 ms across continents |
| Knockback, launch, hanging in the air | **as well as an action game** | the same effect and the gravity attribute; the victim expects no zero delay |
| Invulnerable frames, stagger, poise, parry, riposte, backstab, cancel windows, input buffer | **works** | all are the engine's own bookkeeping once blows are the engine's |
| Guard and guard break | **as the game does them** | the shield's own component tells blows apart by damage type and is disabled by the game itself |
| Several hits a second | **works** | a damage type in one vanilla tag lands every hit (measured) |
| Hit stop | **half**: the enemy freezes, the player's view cannot | |
| Gauges on screen | **as well as an action game** at four fixed places | experience bar, action bar, boss bars, a title line |
| A lock-on camera, a camera that shakes or follows | **impossible** | replaced by a mark on the target and by the blow itself turning toward it |
| Enemies with move sets, mounted and on foot, whose blows are where the weapon is drawn, who track and read the player | **works** | the demo does it |
| Launching and juggling an enemy | **works** | a body the game moves takes a written velocity, again in the air, and hangs at zero gravity (measured) |

## 2. Decision: the model

**A player's blow is the engine's, never the game's.** The held weapon's click deals nothing by itself; it names an intent. Every blow of every fighter, player or enemy, then passes through one description and one rule. This is what makes interruption real: a blow that has a wind-up can be stopped in it, and a trade is lost by whoever is hit first without the poise to take it.

Seven concepts, and no eighth for players or for enemies.

1. **Fighter.** A body that fights: a player, or an enemy's body (a display assembly, or a vanilla mob). It has a **profile**, and at any tick one **action** in one phase.
2. **Gauge.** A bounded number on a fighter: `max`, what refills it (`per_tick` after `delay` ticks without spending, or a named event such as *landed*, *rested*), what happens at empty and at full (an event), and where it is drawn. Stamina, poise, a style meter, a trigger meter, flasks and the count of air moves left are all gauges. Health is the game's own and is never copied.
3. **Action.** A thing a fighter does over time: `startup`, `active`, `recovery`, in ticks. It may carry a `cost` in gauges; a `motion` (impulses on the fighter at named ticks, a gravity scale for a span, and for an enemy how fast it may turn in each phase); a `shape` (where it can touch, a tick at a time, in the fighter's own frame or along a bone of its rig); a `hit` (what it does to one it touches); windows during which the fighter is `invulnerable`, `guarding`, `parrying` or `armoured`; `cancels` (in which ticks, on a hit or always, into which actions); and how it looks and sounds. **A reaction — a flinch, a stagger, being launched, a broken guard — is an action the fighter did not choose**: the same phases and motion, with a `steady` span after it.
4. **Hit.** What an action does to the one it touches: `damage` and its vanilla damage type, `poise` damage, `power` (a level compared with the victim's armour of the moment), the `reaction` it asks for, a `push`, how a guard meets it (`stopped`, `breaks`, `under`), whether it can be parried, a `stop` in ticks, and what either side gains.
5. **Stance.** A named mode of a fighter that selects among its actions and may carry modifiers: mounted or on foot, which weapon is out, one hand or two, a trigger burning.
6. **Intent source.** What proposes a fighter's next action. For a player, an **input map**: a button with the flags that must be down or up, the state required (on the ground, in the air, after which action). For an enemy, a **brain**: rules of the form *when* (distance, bearing, what the target is doing, own gauges, time since) *then* (an action, with a weight). It is the one place the two differ, and each is a list.
7. **Modifier.** A change to a profile's data from outside it: `(path, operation, value)`, carried by gear, a level, a learned move or a stance. Growth adds an action to a move list, widens a cancel, raises a gauge; it edits the same data and nothing else exists for it.

**The hit rule**, one for all fighters, in this order. (1) *Touch*: a shape of an attacker's active action overlaps a victim's body, and this action has not touched this victim within its `rehit` span. (2) *Grace*: the touch is held for the victim's grace span (§5); a defence the victim began in that span counts as begun before the touch. (3) *Void*: an invulnerable victim takes nothing. (4) *Parry*: a parrying victim, facing the attacker, puts the attacker into its `parried` reaction. (5) *Guard*: a guarding victim, facing, pays the hit's guard cost from its guard gauge and takes what the guard lets through; an emptied gauge, or a hit that `breaks`, puts the victim into `guard-broken`. (6) *Damage*: the game's own `damage`, by the attacker, so that armour, toughness, protection and resistance are the game's and are never re-implemented. (7) *Poise*: the victim's poise falls; if it is spent, or the hit's `power` exceeds the victim's armour of the moment, and the victim is not `steady`, the victim's action is dropped — a blow still in its wind-up never lands — and the reaction begins. (8) *Push*, scaled by the game's knockback resistance. (9) *Gains*. (10) *Stop*.

**What it is compiled to.** Structure is compiled out: each action becomes functions with its constants written in, each phase a score, each shape a line a sample point, as the assembly's clips are today; no function interprets a move from storage at run time. Scalars a designer tunes on the field — damage, costs, spans — are scores set by one generated function, so a tuning session changes them live and writes them back. The input side is the held item's components and one enchantment; guard is the game's own component; a push is the game's impulse effect.

## 3. Three profiles, in full

Times are ticks (20 a second), lengths blocks, speeds blocks a tick, damage in half hearts before armour. Every number in A and B is **authored and untuned**: a starting point for §7, not a finding. The names of moves are this record's own.

### A. The weighty fighter (reference: the undead of the Dark Souls games)

*Input map*: attack — light; sneak + attack — heavy; sprint + attack — running blow; the jump key — roll (the jump itself is taken away); use with a shield — guard; sneak + use — parry; use on the flask — drink.

| Gauge | Max | Refill | At empty | Drawn |
|---|---|---|---|---|
| stamina | 100 | 3 a tick after 16 ticks unspent; a quarter of that while guarding | actions that cost are refused; under a guard, `guard-broken` | experience bar |
| poise | 20, plus what armour adds | whole, 100 ticks after the last loss | the next hit staggers | not drawn |
| flasks | 5 | at a fire | — | the stack's count |

| Action | Cost | Startup / active / recovery | Shape | Hit | Windows and cancels |
|---|---|---|---|---|---|
| light 1 | 18 | 6 / 2 / 9 | arc 100°, reach 3.0 | weapon × 1.0, poise 15, flinch, push 0.25 | recovery 4–9: into light 2; 6–9: into roll; buffer 6 |
| light 2 | 16 | 5 / 2 / 10 | the same, mirrored | × 1.05, poise 15, flinch | recovery 6–10: into light 1, roll |
| heavy | 32 | 14 / 3 / 16 | arc 60°, reach 3.4 | × 1.8, poise 40, stagger, push 0.5, `breaks` | armoured from tick 6 to the end of active; recovery 10–16: into roll |
| running blow | 24 | 8 / 3 / 14 | line, reach 3.6 | × 1.3, poise 25, flinch | lunge 0.6 forward at tick 6 |
| plunge | 0 | on landing from 3 or more | disc 2.0 | × 2.0, poise 50, down | — |
| roll | 20 | 10 in all | — | — | invulnerable ticks 1–5; impulse 0.55 along the held direction and 0.22 up at tick 1 (none held: backward, 0.4); buffer 6 |
| guard | 0 | raised after 3 | — | — | guarding while held; a stopped hit costs the hit's guard cost |
| parry | 10 | 2 / 4 / 14 | — | — | parrying during active |
| riposte | 0 | 4 / 1 / 20 | a target within 2.5 in `parried` or `guard-broken` | × 3.0, down | invulnerable throughout |
| backstab | 0 | 4 / 1 / 20 | a walking target within 1.8, from inside its rear 60° | × 2.5, down | invulnerable throughout |
| drink | 1 flask | 28, moving at 0.3 | — | heals 8 | dropped by any reaction |

*Reactions*: flinch 8, stagger 18, guard-broken 30 with the shield disabled for 100, down 34; steady 18 after each. *Growth*: armour adds poise and weight (heavier: roll invulnerable 1–4, recovery longer); a weapon replaces the light and heavy rows; a ring is a modifier.

**What A cannot have.** The body rolling: the camera dips and the player is thrown, and no more. A lock-on camera. A roll that begins on the key across continents. Windows finer than 50 ms. Attacking out of a raised guard without lowering it.

### B. The stylish fighter (reference: Dante of the Devil May Cry games)

*Input map*: attack — the string; forward + attack — thrust; backward + attack — launcher; attack in the air — air string; sneak + attack in the air — plunge; use held — pistols; sneak + a direction — dash; the jump key — jump, and in the air a second jump or, beside an enemy, a step-off; the hotbar slot — which weapon is out; the hand-swap key — trigger.

| Gauge | Max | Refill and loss | Events | Drawn |
|---|---|---|---|---|
| style | 700, seven ranks of 100 | a hit gives 40 × novelty (1, 0.6, 0.3, 0.1 as the same action repeats among the last four hits); falls 2 a tick after 30 ticks without a hit; a hit taken costs 150 | a rank gained or lost | boss bar, the rank its name |
| trigger | 100 | 3 a hit; burns 1 a tick in the `triggered` stance | empty: the stance ends | experience bar |
| air moves | 1 dash, 1 second jump | on landing and on a step-off | — | not drawn |

| Action | Startup / active / recovery | Motion | Hit | Cancels |
|---|---|---|---|---|
| string 1, 2 | 2 / 2 / 6 | — | 4, flinch | on a hit, from active: into anything; on a miss, recovery 3 on: dash, jump |
| string 3 | 4 / 3 / 12 | step 0.3 | 7, stagger, push 0.6 | on a hit: into anything |
| thrust | 3 / 4 / 10 | lunge 1.1 forward at tick 3 | 6, push 0.8 | on a hit: into anything |
| launcher | 4 / 2 / 10 | with jump held at the hit: self 0.85 up | 5, launch (target 0.9 up) | on a hit: into anything |
| air string 1–3 | 2 / 2 / 5 | each hit: self hangs 6 ticks | 4, target 0.25 up and hangs 6 | on a hit: into anything |
| plunge | 3 / until the ground, 20 at most / 12 | self 1.2 down | 8 in a disc of 2.5 on landing, down, target 0.5 up | — |
| pistols | a hit every 3 ticks while held | in the air: self gravity × 0.25 | 1, on the marked target within 16; in the air the target hangs 3 | released at will; holds the style's fall |
| dash | 7 in all | impulse 0.9 along the held direction | — | invulnerable 1–4; from tick 5 into anything; in the air it spends an air move |
| second jump | 1 | self 0.5 up | — | spends an air move |
| step-off | 1 | self 0.55 up | — | in the air within 1.6 of an enemy; cancels any action; returns the air moves |
| weapon change | 0 | — | — | cancels any recovery |
| trigger | 0 | — | — | with 30 or more: the `triggered` stance (damage × 1.3, speed + 15 %) |

*Reactions*: flinch 5, down 14, steady 10; poise 0. *On its enemies*: each hit on a target in the air adds 15 % to its gravity until it lands, so a juggle ends.

**What B cannot have.** The body's acrobatics, in any view. A lock-on camera and moves aimed by stick direction relative to a locked target: direction is relative to where the player looks. Moves that differ by how long attack is held: they move to the use button. Frame-exact tricks of a 60 Hz game: the tick is 50 ms and the connection adds to it. A freeze of the player's own view on impact. Across continents a hit is confirmed a fifth of a second after the click, so a cancel "on hit" is pressed on trust and honoured if the hit came.

### C. The mounted knight (the demo's numbers)

Every number is the demo level's own (`design/knight_numbers.py`, read in the branch's working tree after its commit `6e1f0e80`, while the level was still being changed); only poise is added. *Stances*: `mounted`, then `on-foot` when health falls to 120 of 240. *Gauges*: health 240 (the game's); poise 80, whole again 120 ticks after the last loss, at empty a `reeling` reaction of 40 ticks (**authored**, the one addition). *Armour*: armoured in every wind-up and strike, so a player's blow never interrupts him; only emptied poise does.

| Action (stance) | Wind-up / strike / rest | Motion and tracking | Shape | Hit |
|---|---|---|---|---|
| charge (mounted) | 28 / until 8 past the target / 44 wide turn | follows 7° a tick, fixed 9 before the run; runs at 0.85 | the lance and the horse; two phantom riders a side, 2.6 apart, each 1.5 further back | 20, `breaks`, push 1.75 along and 0.38 up, stagger 18; a phantom: 9, push 0.6, stagger 9; once a charge each |
| sweep (mounted) | 16 / 5 / 17 | follows 8° a tick, fixed 3 before | the drawn weapon, right to left | 11, `stopped`, push 0.85 sideways, stagger 11 |
| cleave (mounted) | 16 + 15 hanging / 3 / 28 | as the sweep | the drawn weapon, downward | 18, `breaks`, push 0.1 and 0.3 down, stagger 18 |
| rear and stamp (mounted) | 34 / ring from 1.5 to 6.5 at 0.5 a tick / 24 | — | a ring on the ground; feet above 0.35 are over it | 12, `under`, push 0.75 outward and 0.42 up, stagger 13 |
| kick (mounted) | 13 / 3 / 14 | — | behind him, 1.5 to 3.9, 0.95 to either side | 12, push 1.1 backward, stagger 14 |
| ride off (mounted) | 46 at 0.4, then 28 to come round | turns 5°, then 9° a tick | — | — |
| slash, slash, heavy (on foot) | 15 / a slash of 4, a second 12 after the first, 16 hanging, the heavy of 3 / 26 | follows 9° a tick, fixed 3 before; steps 0.14 | the drawn weapon | 10, 10, 17; the heavy `breaks` |
| heavy alone (on foot) | 15 + 16 / 3 / 22 | as above | the drawn weapon | 17, `breaks` |
| leap (on foot) | 18 / 12 in the air / 26 | the landing place fixed 4 before | a disc of 3.2 where he lands | 16, `breaks`, push 0.9 outward and 0.38 up, stagger 17 |

*Brain (mounted)*: nobody within 22 — ride the beat; a target at 13 or more and 90 ticks since the last charge — charge; a target within 3.5 — a near blow (sweep 40, cleave 40, rear 20 of a hundred; struck during the wind-up, the cleave 75); a body within 3.6 and 70° of straight behind — kick; three near blows given — ride off, come round, charge; a target seen drinking — charge from 8 or more, else close in. *Brain (on foot)*: a target within 3.2 — the chain 55 of a hundred, else the heavy alone (struck during the wind-up: the chain 30); a target between 5 and 12 and 120 ticks since the last leap — leap.

**What the model does not say about him.** Nothing of his is outside it. His phantoms are further shapes of one action with their own hit; his horse's kick is an action of the one fighter; being unhorsed is a stance change on a gauge's event.

## 4. Where it lives

- **An engine surface, in the end.** The model is one optional document of a campaign, `combat`, beside the staged documents: profiles, actions, gauges, stances, input maps, brains, modifiers. `delvec` compiles it. A campaign that declares none compiles exactly as it does today, byte for byte, and the determinism tests hold that.
- **Content, first.** ADR-0041 §4.7 stands: until a second campaign repeats it, the system is the demo campaign's own content, written by a generator that reads this document's form. Promotion is then a port of that generator into the compiler, not a redesign. The castle campaign is the second campaign, and fires the gate.
- **What only the engine can hold**, and is therefore engine work at promotion and not before: shapes computed from the same poses as an assembly's drawn parts (the compiler already holds the poses); the vanilla tags the hit rule needs in the game's own namespace (the tag that lets several hits land), which a campaign's namespace cannot write; the bot's new inputs (§6); and the reading below.
- **Read.** A fighter is a body, where its mark says, of the size its rig has. Every hit is a write of Harm, and the union of an enemy's shapes over the ground it may cover is its harm frame; that frame lies inside a declared place of danger, as any `damage` must.
- **Bounded.** Movement the engine imposes is a way of moving the reach graph does not know (ADR-0041 §6, F1). Two bounds keep the proofs whole. A player's own motion (a roll, a dash, a lunge) is admitted outside a declared arena only while its landing envelope, flown by the engine's own movement simulator, lies inside what a sprint and a jump already reach; otherwise it is refused there by name. A push an enemy deals is bounded by that enemy's ground widened by the furthest throw, and inside that frame the proofs assume the worst: a thrown body may be anywhere in it, so every cell of it must be returnable and no shut way may lie across it.
- **Stated.** That a fight can be won remains a granted step and the designer's call. A campaign that wants more declares it as an intent (§6), and a declared intent is proved or refused.
- **The forbidden loop.** Growth here is gear, moves and gauges that change at places the story puts them. A loop in which fights are repeated to raise numbers is a forbidden zone of the constitution and is not designed here.

**Interpreter against compiled-out functions.** An interpreter keeps every move in storage and one set of functions walks it. It would let a move be changed without a build; it pays for that on every tick with NBT reads, it hides every constant from the command walk and from the shallow reading of ADR-0041 §4.3, and it makes the shape of a blow something no proof can see. Compiled-out functions cost a build to change a structure and nothing at run time; the demo is the existence proof, 786 functions and 6,363 lines for one knight. **Compiled out, with tuned scalars in scores.** The cost a tick is **not measured**. Counted from the demo's functions: its tick walks about 150 lines for one knight and one player while he winds up, and about 32 more a player while a weapon is active. By that count four players and six enemies are a low number of thousands of lines at the worst tick. The budget this record sets, to be held by measurement in §7: the whole system under 5 ms of a 50 ms tick at four players and eight fighters, read from the server's own `tick query`.

## 5. Network and fairness

Friends play across continents; a round trip of 200 ms is a first-class case, not a degraded one.

- **The shortest blow a player can answer on sight** is two one-way delays, a reaction and a tick: about 6 ticks with no delay, 8 at 100 ms, 10 at 200 ms (record §7). **A wind-up meant to be answered on sight is 12 ticks or more.** A faster blow is legitimate only as the known continuation of a string.
- **A defence is judged where the defender saw it.** A hit on a player is held for that player's grace span before it resolves, and a roll, guard or parry begun in the span counts. The span is one tick for a near player and up to four for a far one. Nothing in the pinned game lets content read a connection's delay, so the span is the player's own setting at the camp, or the result of a short timing drill there. Its price is that a far player's pain arrives up to a fifth of a second after the blow is seen to land — which it already does.
- **The player's own blow** swings at once on the client and is resolved on the server after its startup; its result is seen a round trip later. Enemies are the server's own, so what the player aims at is where the server has it, a few ticks ahead of where it is drawn; shapes are measured where the body is drawn, as the demo does.
- **What no profile may ask of a far player.** A dodge that starts on the key. A parry window under four ticks without the grace span. A cancel that must be pressed *after* seeing the hit confirmed in under 300 ms. An answer to a blow with a wind-up under 12 ticks. Profile B is therefore playable across continents as committed strings and not as reaction play; profile A is playable whole, with a heavier roll.

## 6. How it is proved by machine

The constitution leaves winnability and dodgeability to the designer. Each claim below is therefore an **intent a combat document may declare**; undeclared, its check reports; declared, it refuses.

| Claim | Static, in the build | On the pinned server |
|---|---|---|
| A blow is where it is drawn | shapes and drawn parts come from one computation; a test holds every sample point to the drawn weapon at the tick the client draws it | a trial stands a test body on the drawn path and beside it: touched, and not touched. What the client actually draws is judged once a rig, by eye, on stills |
| Every blow has an answer | each enemy action names its answers (roll through, guard, step out, jump, out-range); the build checks the wind-up against §5's floor, a guard's cost against the gauge, a step's distance against walking speed over the wind-up | a bot gives the named answer at every input time in a swept window and at injected delays of 0, 100 and 200 ms; the answer holds over a window at least as wide as declared. A sweep, not a repetition: the run is deterministic |
| No stagger lock | a search over the enemy's brain, a finite machine in ticks, for a sequence that leaves the victim fewer free ticks than declared between reactions; `steady` makes it false by construction, and the search proves the numbers | a bot that never acts is struck through a whole fight; the free ticks between reactions are read |
| A trade loses | the race in numbers: the trader's damage between interruptions against the enemy's | a bot stands in reach and swings without stopping, in the best kit: it loses every fight of ten and takes less than a declared share of the enemy's health |
| The fight can be won | — | a bot that gives each blow its answer and strikes in the rests wins; the time to kill is stated |
| The cost a tick | the count of lines at the worst tick | `tick query` under four bots and the declared fighters |

Each server row is a play of ADR-0041 §4.6 whose steps are performed, not granted. The bot needs three inputs it does not have — an attack click with no target, a held use, the movement flags as buttons — and needs to read this version's velocity packet, which the pinned bot library decodes wrongly (record §2): until it does, no trial of imposed movement is judged by a bot's position.

## 7. The road

Each step is a duel on the superflat field, judged in minutes, served with a switch that adds 0, 100 or 200 ms of delay. The riskiest unknown is first: **whether a blow and a roll that the server times still feel like the player's own.**

1. **A blow and a roll, against a post.** Profile A's light blow and roll, and a post that swings a beam on a beat. *Settles*: the feel of an engine-timed blow and an engine-thrown roll at three delays; whether two impulses in quick succession add; the grace span. *Stop or turn*: if the blow feels late at 100 ms, the player's light blow goes back to the game's instant hit and only enemies and heavy blows keep phases — the model narrows to what the demo level already does by hand; if the roll's late start is unacceptable, the roll becomes invulnerability plus the player's own sprint, with no throw.
2. **The whole of profile A against the knight on foot.** Stamina, guard and its breaking, parry and riposte, stagger both ways, poise. *Settles*: that a trade loses and an answer wins, by the bots of §6 and by hand. *Stop or turn*: a lock the search did not see; a guard that is still the best answer to everything.
3. **The mounted knight from the document.** His whole move list and brain as profile C, generated; the hand-built demo retired. *Settles*: that the model states a real boss with nothing beside it; the cost a tick, measured. *Stop or turn*: anything of his that needs a line outside the model is the model's defect and is fixed there; a tick over budget turns shapes coarser before anything else.
4. **Profile B against a dummy and three light enemies.** Launcher, air string, step-off, dash, style. *Settles*: the other end of the range, juggling, several enemies at once. *Stop or turn*: if air play does not read at 100 ms, the range the system promises is stated narrower, and B ships as ground play.
5. **Growth.** The camp swaps armour, weapon and one learned move; each is a modifier. *Settles*: that growth is the same data.
6. **Promotion.** The spec, the `combat` document in `delvec`, its gallery elements, the bot's inputs; this record finalised against what was built.

## 8. Where this is unsound, or unknown

- No vanilla client was watched in this round. Everything about what a client shows is read from the jar or taken from the demo.
- The cost a tick is a count of lines, not a time.
- The grace span trusts a setting the player chooses; a player can set it high and be forgiven more. In a game without player-against-player fights this is their own difficulty setting; it is stated, not defended.
- The bounds of §4 on imposed movement are designs; the envelope test against the movement simulator does not exist.
- A vanilla mob with no profile still hits as the game hits. It is admitted as a fighter with a default profile whose blows arrive through the game; the hit rule's void step must then also stand against the game's own damage, by the immunity effect the record names, which was not tried.
- Profiles A and B are untuned numbers.

## Design judgements that are not the engine's

In a player's terms, each with the default this record starts from.

- **Which key rolls.** Default: the jump key for the weighty fighter, who then cannot jump; sneak with a direction for the stylish one.
- **How heavy the first profile is**: how long a roll protects, how long a stagger lasts, how much a guard costs. Default: §3 A, then the field.
- **Whether a far player's forgiveness is their own setting or a drill at the camp.** Default: a setting, three steps.
- **How growth is earned.** Gear and moves at places the story puts them is inside the constitution; levels bought with what fights drop is a loop the constitution forbids, and allowing it is a change to that line.
- **Whether the stylish end is promised at all across continents**, or named as a near-play profile. Default: decided after step 4.
- **Whether a character carries from one campaign to the next.** Not designed here; it is a question about images, not about fights.

## Consequences

- The player's weapon stops being a vanilla weapon wherever the system governs it: reach, cooldown and damage become the profile's.
- The assembly (spec-0082) gains a consumer: its clips carry shapes. The trap of hand-placed damage boxes beside a clip goes.
- The harness gains inputs and a packet reading; the trial gains performed fight steps.
- spec-0023's arithmetic of a fight is superseded where a combat document is declared, since the blow is no longer the kit's ordinary swing.

## Revisit triggers

- Step 1 turns: this record is rewritten around the narrower model before anything else is built.
- The pinned version moves: the item components of record §1 are re-read, since the whole input side rests on them.
- A measured tick over budget at four players and eight fighters.
- A second campaign states a combat document: the promotion of step 6 is due.

## Sources

- **Cited**: the record's §8 and §9, with their standings; spec-0082 and spec-0094 for the assembly; ADR-0041 for the three standings and the play.
- **Authored here**: the seven concepts; a reaction as an unchosen action; the hit rule's order; the grace span that judges a defence where the defender saw it; the two bounds on imposed movement; every number of profiles A and B.
- **Unsupported, and named as such**: the cost a tick; the immunity effect against the game's own damage; the feel of anything.
