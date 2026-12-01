#> The Gallery: a cutscene's stand-in wears its player's own profile, facing and gear
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
execute at @s run tp @s ~ ~ ~ 90 0
item replace entity @s armor.chest with minecraft:iron_chestplate
item replace entity @s weapon.mainhand with minecraft:stick
item replace entity @s armor.head with minecraft:air
execute at @s run function gallery:cs_standin
execute at @s store success score #sti_body dw.sys if entity @e[type=minecraft:mannequin,tag=dw_standin_new,distance=..0.01]
assert score #sti_body dw.sys matches 1
data remove storage dw:sti id
execute at @s run data modify storage dw:sti id set from entity @n[type=minecraft:mannequin,tag=dw_standin_new,distance=..0.01] profile.id
execute store success score #sti_other dw.sys run data modify storage dw:sti id set from entity @s UUID
assert score #sti_other dw.sys matches 0
execute at @s store result score #sti_yaw dw.sys run data get entity @n[type=minecraft:mannequin,tag=dw_standin_new,distance=..0.01] Rotation[0] 100
assert score #sti_yaw dw.sys matches 9000
execute at @s store success score #sti_gear dw.sys if entity @e[type=minecraft:mannequin,tag=dw_standin_new,distance=..0.01,nbt={equipment:{chest:{id:"minecraft:iron_chestplate"},mainhand:{id:"minecraft:stick"}}}]
assert score #sti_gear dw.sys matches 1
execute at @s store success score #sti_head dw.sys if entity @e[type=minecraft:mannequin,tag=dw_standin_new,distance=..0.01,nbt={equipment:{head:{}}}]
assert score #sti_head dw.sys matches 0
execute at @s run kill @e[type=minecraft:mannequin,tag=dw_standin_new,distance=..0.01]
item replace entity @s armor.chest with minecraft:air
item replace entity @s weapon.mainhand with minecraft:air
