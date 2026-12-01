#> The Gallery: npc `npc/curator`'s cast ladder selects each declared clause's own scene
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
tag @p add dw_t_clad_curator
# Every phase pins EVERYTHING the ladder reads — quest actives,
# branch flags, datums. The batch is one shared server; a term left
# undriven is decided by whichever sibling template ran last.
# -- no declaring quest has begun: the stage-6 root governs (scene 0) --
scoreboard players set #party dw.qa_near_hall 0
scoreboard players set #party dw.qa_the_reliquary 0
scoreboard players set #party dw.qa_long_hall 0
scoreboard players set #party dw.qa_far_hall 0
execute as @a[tag=dw_t_clad_curator,limit=1] run function gallery:cast_curator
assert score @a[tag=dw_t_clad_curator,limit=1] dw.cast matches 0
# -- clause 1: quest `quest/near-hall` placement 0 -> scene 1 --
scoreboard players set #party dw.qa_near_hall 1
scoreboard players set #party dw.qa_the_reliquary 0
scoreboard players set #party dw.qa_long_hall 0
scoreboard players set #party dw.qa_far_hall 0
execute as @a[tag=dw_t_clad_curator,limit=1] run function gallery:cast_curator
assert score @a[tag=dw_t_clad_curator,limit=1] dw.cast matches 1
# -- clause 2: quest `quest/the-reliquary` placement 0 -> `"unchanged"`, scene 1 --
scoreboard players set #party dw.qa_near_hall 1
scoreboard players set #party dw.qa_the_reliquary 1
scoreboard players set #party dw.qa_long_hall 0
scoreboard players set #party dw.qa_far_hall 0
execute as @a[tag=dw_t_clad_curator,limit=1] run function gallery:cast_curator
assert score @a[tag=dw_t_clad_curator,limit=1] dw.cast matches 1
# -- clause 3: quest `quest/long-hall` placement 0 -> `"unchanged"`, scene 1 --
scoreboard players set #party dw.qa_near_hall 1
scoreboard players set #party dw.qa_the_reliquary 1
scoreboard players set #party dw.qa_long_hall 1
scoreboard players set #party dw.qa_far_hall 0
execute as @a[tag=dw_t_clad_curator,limit=1] run function gallery:cast_curator
assert score @a[tag=dw_t_clad_curator,limit=1] dw.cast matches 1
# -- clause 4: quest `quest/far-hall` placement 0 -> `"unchanged"`, scene 1 --
scoreboard players set #party dw.qa_near_hall 1
scoreboard players set #party dw.qa_the_reliquary 1
scoreboard players set #party dw.qa_long_hall 1
scoreboard players set #party dw.qa_far_hall 1
execute as @a[tag=dw_t_clad_curator,limit=1] run function gallery:cast_curator
assert score @a[tag=dw_t_clad_curator,limit=1] dw.cast matches 1
