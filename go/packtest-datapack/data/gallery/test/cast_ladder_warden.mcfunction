#> The Gallery: npc `npc/warden`'s cast ladder selects each declared clause's own scene
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
tag @p add dw_t_clad_warden
# Every phase pins EVERYTHING the ladder reads — quest actives,
# branch flags, datums. The batch is one shared server; a term left
# undriven is decided by whichever sibling template ran last.
# -- no declaring quest has begun: the stage-6 root governs (scene 0) --
scoreboard players set #party dw.qa_near_hall 0
execute as @a[tag=dw_t_clad_warden,limit=1] run function gallery:cast_warden
assert score @a[tag=dw_t_clad_warden,limit=1] dw.cast matches 0
# -- clause 1: quest `quest/near-hall` placement 0 -> scene 1 --
scoreboard players set #party dw.qa_near_hall 1
execute as @a[tag=dw_t_clad_warden,limit=1] run function gallery:cast_warden
assert score @a[tag=dw_t_clad_warden,limit=1] dw.cast matches 1
