#> The Gallery: npc `npc/groom`, a minecraft:cat, stands with the variant it declares (2 field(s))
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
execute store result score #var_groom dw.sys if entity @e[type=minecraft:cat,tag=dw_npc_groom,nbt={CollarColor:11b,variant:"minecraft:tabby"}]
assert score #var_groom dw.sys matches 1
