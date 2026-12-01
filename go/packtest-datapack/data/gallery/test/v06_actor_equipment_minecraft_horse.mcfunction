#> The Gallery: actor `actor/destrier`, a minecraft:horse, keeps its gear across unleash (spec-0021)
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
kill @e[tag=dw_actor_destrier]
function gallery:spawn_actor_destrier
execute store success score #aeqp dw.sys if data entity @e[tag=dw_pup_destrier,limit=1] equipment.body{id:"minecraft:iron_horse_armor"}
assert score #aeqp dw.sys matches 1
execute store success score #aeqp dw.sys if data entity @e[tag=dw_pup_destrier,limit=1] equipment.saddle{id:"minecraft:saddle"}
assert score #aeqp dw.sys matches 1
function gallery:unleash_destrier
execute store success score #aeqt dw.sys if data entity @e[tag=dw_actor_destrier,tag=!dw_pup_destrier,limit=1] equipment.body{id:"minecraft:iron_horse_armor"}
assert score #aeqt dw.sys matches 1
execute store success score #aeqt dw.sys if data entity @e[tag=dw_actor_destrier,tag=!dw_pup_destrier,limit=1] equipment.saddle{id:"minecraft:saddle"}
assert score #aeqt dw.sys matches 1
kill @e[tag=dw_actor_destrier]
