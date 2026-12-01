#> The Gallery: actor `actor/hall-page`, a minecraft:villager, keeps its gear across unleash (spec-0021)
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
kill @e[tag=dw_actor_hall_page]
function gallery:spawn_actor_hall_page
execute store success score #aeqp dw.sys if data entity @e[tag=dw_pup_hall_page,limit=1] equipment.mainhand{id:"minecraft:paper"}
assert score #aeqp dw.sys matches 1
function gallery:unleash_hall_page
execute store success score #aeqt dw.sys if data entity @e[tag=dw_actor_hall_page,tag=!dw_pup_hall_page,limit=1] equipment.mainhand{id:"minecraft:paper"}
assert score #aeqt dw.sys matches 1
kill @e[tag=dw_actor_hall_page]
