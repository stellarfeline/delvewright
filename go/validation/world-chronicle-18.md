# World chronicle — `world/18`

Campaign: `gallery`

Flag assignment: flag/hall-open=set, flag/hall-sealed=set, flag/skipped-the-label=set, flag/count-reached=unset, flag/loft-went-dark=unset, flag/read-the-label=unset, flag/saw-the-reliquary=unset

Entered by: option #3 of `npc/curator`

## The storyline

1. **arrives** (quest `quest/near-hall`) — The party arrives in the near hall and the Curator looks up.
   - subject: `npc/curator`
2. **learns** (objective `obj/hear-the-curator`) — The Curator tells them what the hall is for.
   - subject: `npc/curator`
3. **departs** (choice `npc/curator dlg/curator-root#3`) — The lectern is left behind unread.
   - subject: `anchor/lectern`
4. **opens** (effect `/content/quests/0/on_objective_complete/obj/hear-the-curator/7`) — The lid over the terrace pit drops away, and the pit's bottom starts to kill.
   - subject: `anchor/lid`
5. **arrives** (effect `/content/quests/0/on_objective_complete/obj/hear-the-curator/8`) — The standard-bearer takes the march with the colours.
   - subject: `actor/standard-bearer`
6. **opens** (objective `obj/press-the-case`) — The case opens under their hand.
   - subject: `anchor/pedestal`
7. **gains** (objective `obj/take-the-emeralds`) — They take the emeralds out of the case.
   - subject: `anchor/pedestal`
8. **arrives** (effect `/content/quests/0/on_objective_complete/obj/take-the-emeralds/1/steps/3/effects/0`) — An usher comes out onto the speaking row and stands there for the rest of the visit.
   - subject: `actor/hall-usher`
9. **arrives** (effect `/content/quests/0/on_objective_complete/obj/take-the-emeralds/1/steps/4/effects/0`) — A page follows the usher out and takes the mark beside him, not the one he is standing on.
   - subject: `actor/hall-page`
10. **arrives** (effect `/content/quests/0/on_objective_complete/obj/take-the-emeralds/1/steps/5/effects/0`) — An armoured figure is set on the speaking row between the usher and the page, a statue in iron that never moves.
   - subject: `actor/hall-sentry`
11. **arrives** (effect `/content/quests/0/on_objective_complete/obj/take-the-emeralds/1/steps/6/effects/0`) — A barded, saddled horse is led to the mouth of the annex and left standing there.
   - subject: `actor/destrier`
12. **arrives** (objective `obj/reach-the-counter`) — They reach the counter.
   - subject: `npc/factor`
13. **departs** (effect `/content/quests/0/on_objective_complete/obj/reach-the-counter/0`) — The Curator walks to the case.
   - subject: `npc/curator`
14. **arrives** (effect `/content/quests/0/on_objective_complete/obj/reach-the-counter/4`) — The Warden goes over the wall line rather than round it.
   - subject: `npc/warden`
15. **gains** (objective `obj/take-the-seal`) — They knock the seal out of its frame.
   - subject: `anchor/seal-frame`
16. **gains** (objective `obj/take-the-second-seal`) — They knock the second seal out of its frame.
   - subject: `anchor/second-seal-frame`
17. **gains** (objective `obj/lay-an-emerald`) — The party leaves one emerald on the Factor's tray.
   - subject: `npc/factor`
18. **arrives** (objective `obj/raise-the-seal`) — the seal is held up in the hall
19. **opens** (effect `/content/quests/0/on_complete/0`) — The main gate goes up.
   - subject: `anchor/gate-main`
20. **arrives** (effect `/content/quests/0/on_complete/2`) — The Marshal takes the far hall.
   - subject: `npc/marshal`
21. **departs** (effect `/content/quests/0/on_complete/3`) — The Warden steps behind the wall and does not come back.
   - subject: `npc/warden`
22. **learns** (quest `quest/long-hall`) — the party learns the hall runs on
23. **arrives** (objective `obj/arrive-at-the-porch`) — the party arrives on the long hall's porch
24. **arrives** (effect `/content/quests/3/on_objective_complete/obj/arrive-at-the-porch/0`) — the porch is where the party comes back to
   - subject: `anchor/long-hall-porch`
25. **arrives** (effect `/content/quests/3/on_objective_complete/obj/arrive-at-the-porch/7`) — Something digs up out of the porch floor behind the party.
   - subject: `actor/the-sleeper`
26. **arrives** (objective `obj/reach-the-hall-end`) — the party reaches the lit end of the long hall
27. **departs** (effect `/content/quests/3/on_objective_complete/obj/reach-the-hall-end/0`) — Whatever came up out of the porch is gone when the party looks back.
   - subject: `actor/the-sleeper`
28. **arrives** (effect `/content/quests/3/on_objective_complete/obj/reach-the-hall-end/1`) — A hen gets loose in the yard's west lane.
   - subject: `anchor/long-hall-hen-run`
29. **dies** (objective `obj/catch-the-hen`) — the yard's loose hen is caught
30. **gains** (objective `obj/ride-clover`) — the party rides the pig back and picks the hen's feather up off the flags
   - subject: `anchor/long-hall-hen-run`
31. **gains** (objective `obj/fish-off-the-slip`) — the party casts a line off the slip and lands two salmon
   - subject: `anchor/long-hall-slip`
32. **gains** (objective `obj/lay-the-toll`) — the party lays one of its salmon on the basin's near rim, the toll for the boat
   - subject: `anchor/long-hall-near-rim`
33. **opens** (objective `obj/row-the-basin`) — the party rows the basin and throws the sluice lever on its far bank
   - subject: `anchor/long-hall-far-bank`
34. **arrives** (effect `/content/quests/3/on_objective_complete/obj/row-the-basin/2`) — A frog climbs out of the basin onto its west rim.
   - subject: `actor/basin-frog`
35. **gains** (objective `obj/open-the-crate`) — the party comes alongside the floating crate and opens it from the boat
   - subject: `anchor/long-hall-crate`
36. **learns** (objective `obj/ask-the-groom`) — The groom tells the party the cart still runs.
   - subject: `npc/groom`
37. **departs** (choice `npc/groom dlg/groom-root#1`) — They thank the groom.
   - subject: `npc/groom`
38. **arrives** (objective `obj/ride-the-line`) — the party rides the cart to the end of its line
39. **learns** (objective `obj/land-the-spark`) — the Tide Spark lands its first blow
40. **arrives** (objective `obj/enter-the-works`) — the party steps through the fence gate into the works
41. **learns** (objective `obj/hit-the-target`) — an arrow strikes the works' target dead centre
42. **learns** (objective `obj/stand-on-the-plate`) — the party stands on the works' stone plate
43. **learns** (objective `obj/throw-the-levers`) — two of the works' levers are thrown and the third is left alone
44. **arrives** (objective `obj/enter-the-vault`) — the party walks into the vault the levers opened
45. **arrives** (objective `obj/enter-the-cistern`) — the party crosses the dry trough to the lip of the cistern's pit
46. **arrives** (objective `obj/climb-to-the-ledge`) — the party swims the filled pit and climbs onto the ledge
47. **arrives** (objective `obj/walk-the-culvert`) — the party walks into the culvert the drained trough uncovered
48. **arrives** (quest `quest/far-hall`) — Past the wall the far hall is already mustering.
   - subject: `anchor/muster`
49. **arrives** (objective `obj/back-in-the-hall`) — the party is set back down in the gallery hall
50. **arrives** (effect `/content/quests/1/on_objective_complete/obj/back-in-the-hall/0`) — the hearth is where the party comes back to again
   - subject: `anchor/hearth`
51. **arrives** (objective `obj/answer-the-marshal`) — The Marshal stops the party at the muster line and asks after the lectern.
   - subject: `npc/marshal`
52. **believes** (choice `npc/marshal dlg/marshal-skipped#3`) — The Marshal takes the party's word for the hall, there being nothing else to take.
   - subject: `npc/marshal`
53. **arrives** (effect `/content/quests/1/on_objective_complete/obj/answer-the-marshal/0`) — The muster forms up beyond the wall once the Marshal has the party's answer.
   - subject: `anchor/muster`
54. **gains** (effect `/content/quests/1/on_objective_complete/obj/answer-the-marshal/3`) — The muster glows where it stands, so the party can count it.
   - subject: `wave/muster`
55. **arrives** (effect `/content/quests/1/on_objective_complete/obj/answer-the-marshal/4`) — The spider lets itself down from the rafters while the muster forms up.
   - subject: `actor/rafter-spider`
56. **dies** (objective `obj/clear-the-muster`) — The muster is put down.
   - subject: `actor/sergeant`
57. **arrives** (effect `/content/quests/1/on_objective_complete/obj/clear-the-muster/1`) — Something large comes off the rafters.
   - subject: `actor/hall-moth`
58. **believes** (effect `/content/quests/1/on_objective_complete/obj/clear-the-muster/2`) — It stops circling and comes down.
   - subject: `actor/hall-moth`
59. **arrives** (effect `/content/quests/1/on_objective_complete/obj/clear-the-muster/3`) — The bearer carries the colours up to the vantage.
   - subject: `actor/standard-bearer`
60. **departs** (effect `/content/quests/1/on_objective_complete/obj/clear-the-muster/9`) — The colours are struck.
   - subject: `actor/standard-bearer`
61. **loses** (effect `/content/quests/1/on_objective_complete/obj/clear-the-muster/10`) — The Factor gives up the counter and the hall loses its trade.
   - subject: `npc/factor`
62. **seals** (effect `/content/quests/1/on_objective_complete/obj/clear-the-muster/11`) — The main gate comes down again.
   - subject: `anchor/gate-main`
63. **arrives** (effect `/content/quests/1/on_objective_complete/obj/clear-the-muster/25`) — The spider takes the yard the long way, on its feet.
   - subject: `actor/rafter-spider`
64. **dies** (effect `/content/quests/1/on_objective_complete/obj/clear-the-muster/26`) — The spider is put down where it landed.
   - subject: `actor/rafter-spider`
65. **arrives** (effect `/content/quests/1/on_objective_complete/obj/clear-the-muster/35`) — The Marshal climbs the course and drops into the yard.
   - subject: `npc/marshal`
66. **departs** (effect `/content/quests/1/on_objective_complete/obj/clear-the-muster/36`) — The Marshal leaves the yard once the muster is answered for.
   - subject: `npc/marshal`
67. **arrives** (effect `/content/quests/1/on_objective_complete/obj/clear-the-muster/38`) — With the main gate down again, the party comes back where the muster stood, on the far side where the way goes on.
   - subject: `anchor/muster`
68. **loses** (effect `/content/quests/1/on_objective_complete/obj/clear-the-muster/39`) — The party's blow knocks it back.
   - subject: `actor/hall-moth`
69. **gains** (objective `obj/take-the-bone`) — They pick the muster's bone up off the flagstones.
   - subject: `anchor/muster`
70. **learns** (objective `obj/hear-the-hall-fall-quiet`) — the far hall falls quiet
71. **arrives** (objective `obj/walk-the-long-gallery`) — The long gallery on the roof lets the party through to its end room.
72. **arrives** (effect `/content/quests/1/on_objective_complete/obj/walk-the-long-gallery/0`) — A bat drops from the rafters and keeps the loft's lamps.
   - subject: `wave/loft-bat`
73. **arrives** (objective `obj/climb-the-loft`) — They climb the flight they put back and come out over the hall.
   - subject: `anchor/loft`
74. **arrives** (objective `obj/board-the-ferry`) — They step down onto the ferry's deck.
   - subject: `anchor/ferry-deck`
75. **gains** (effect `/content/quests/1/on_objective_complete/obj/board-the-ferry/0`) — The ferry's tiller answers anyone aboard.
   - subject: `anchor/ferry-deck`
76. **gains** (effect `/content/quests/1/on_objective_complete/obj/board-the-ferry/1`) — The ferryman's barrel is stocked for the crossing.
   - subject: `anchor/cabin-barrel`
77. **arrives** (objective `obj/cross-the-strait`) — They step off the ferry into the sealed cabin.
   - subject: `anchor/cabin`
78. **arrives** (objective `obj/climb-onto-the-cabin`) — They climb the ladder on the cabin's wall and come out on its roof.
   - subject: `anchor/cabin-roof`
79. **arrives** (objective `obj/reach-the-end`) — They come to the end of the hall.
   - subject: `anchor/exit`
80. **survives** (effect `/content/quests/1/on_complete/2`) — The hall goes quiet behind them, and the struck hearth still holds its warmth.
   - subject: `anchor/exit`
81. **arrives** (effect `/content/quests/1/on_complete/3`) — A lane opens down the far hall behind them.
   - subject: `anchor/march`

## Endings reached

- `ending/the-hall-remembers`
