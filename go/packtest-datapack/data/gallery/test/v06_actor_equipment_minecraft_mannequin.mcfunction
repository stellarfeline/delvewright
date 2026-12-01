#> The Gallery: actor `actor/standard-bearer`, a minecraft:mannequin, keeps its gear across unleash (spec-0021)
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
kill @e[tag=dw_actor_standard_bearer]
function gallery:spawn_actor_standard_bearer
execute store success score #aeqp dw.sys if data entity @e[tag=dw_pup_standard_bearer,limit=1] equipment.mainhand{id:"minecraft:white_banner"}
assert score #aeqp dw.sys matches 1
execute store success score #aeqp dw.sys if data entity @e[tag=dw_pup_standard_bearer,limit=1] equipment.offhand{id:"minecraft:firework_rocket"}
assert score #aeqp dw.sys matches 1
execute store success score #aeqp dw.sys if data entity @e[tag=dw_pup_standard_bearer,limit=1] equipment.head{id:"minecraft:chainmail_helmet"}
assert score #aeqp dw.sys matches 1
execute store success score #aeqp dw.sys if data entity @e[tag=dw_pup_standard_bearer,limit=1] equipment.chest{id:"minecraft:chainmail_chestplate"}
assert score #aeqp dw.sys matches 1
function gallery:unleash_standard_bearer
execute store success score #aeqt dw.sys if data entity @e[tag=dw_actor_standard_bearer,tag=!dw_pup_standard_bearer,limit=1] equipment.mainhand{id:"minecraft:white_banner"}
assert score #aeqt dw.sys matches 1
execute store success score #aeqt dw.sys if data entity @e[tag=dw_actor_standard_bearer,tag=!dw_pup_standard_bearer,limit=1] equipment.offhand{id:"minecraft:firework_rocket"}
assert score #aeqt dw.sys matches 1
execute store success score #aeqt dw.sys if data entity @e[tag=dw_actor_standard_bearer,tag=!dw_pup_standard_bearer,limit=1] equipment.head{id:"minecraft:chainmail_helmet"}
assert score #aeqt dw.sys matches 1
execute store success score #aeqt dw.sys if data entity @e[tag=dw_actor_standard_bearer,tag=!dw_pup_standard_bearer,limit=1] equipment.chest{id:"minecraft:chainmail_chestplate"}
assert score #aeqt dw.sys matches 1
kill @e[tag=dw_actor_standard_bearer]
