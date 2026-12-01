#> The Gallery: actor `actor/sergeant`, a minecraft:zombie, keeps its gear across unleash (spec-0021)
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
kill @e[tag=dw_actor_sergeant]
function gallery:spawn_actor_sergeant
execute store success score #aeqp dw.sys if data entity @e[tag=dw_pup_sergeant,limit=1] equipment.mainhand{id:"minecraft:iron_sword"}
assert score #aeqp dw.sys matches 1
execute store success score #aeqp dw.sys if data entity @e[tag=dw_pup_sergeant,limit=1] equipment.offhand{id:"minecraft:shield"}
assert score #aeqp dw.sys matches 1
execute store success score #aeqp dw.sys if data entity @e[tag=dw_pup_sergeant,limit=1] equipment.head{id:"minecraft:iron_helmet"}
assert score #aeqp dw.sys matches 1
execute store success score #aeqp dw.sys if data entity @e[tag=dw_pup_sergeant,limit=1] equipment.chest{id:"minecraft:iron_chestplate"}
assert score #aeqp dw.sys matches 1
execute store success score #aeqp dw.sys if data entity @e[tag=dw_pup_sergeant,limit=1] equipment.legs{id:"minecraft:leather_leggings"}
assert score #aeqp dw.sys matches 1
execute store success score #aeqp dw.sys if data entity @e[tag=dw_pup_sergeant,limit=1] equipment.feet{id:"minecraft:leather_boots"}
assert score #aeqp dw.sys matches 1
function gallery:unleash_sergeant
execute store success score #aeqt dw.sys if data entity @e[tag=dw_actor_sergeant,tag=!dw_pup_sergeant,limit=1] equipment.mainhand{id:"minecraft:iron_sword"}
assert score #aeqt dw.sys matches 1
execute store success score #aeqt dw.sys if data entity @e[tag=dw_actor_sergeant,tag=!dw_pup_sergeant,limit=1] equipment.offhand{id:"minecraft:shield"}
assert score #aeqt dw.sys matches 1
execute store success score #aeqt dw.sys if data entity @e[tag=dw_actor_sergeant,tag=!dw_pup_sergeant,limit=1] equipment.head{id:"minecraft:iron_helmet"}
assert score #aeqt dw.sys matches 1
execute store success score #aeqt dw.sys if data entity @e[tag=dw_actor_sergeant,tag=!dw_pup_sergeant,limit=1] equipment.chest{id:"minecraft:iron_chestplate"}
assert score #aeqt dw.sys matches 1
execute store success score #aeqt dw.sys if data entity @e[tag=dw_actor_sergeant,tag=!dw_pup_sergeant,limit=1] equipment.legs{id:"minecraft:leather_leggings"}
assert score #aeqt dw.sys matches 1
execute store success score #aeqt dw.sys if data entity @e[tag=dw_actor_sergeant,tag=!dw_pup_sergeant,limit=1] equipment.feet{id:"minecraft:leather_boots"}
assert score #aeqt dw.sys matches 1
kill @e[tag=dw_actor_sergeant]
