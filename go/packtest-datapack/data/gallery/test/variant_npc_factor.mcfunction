#> The Gallery: npc `npc/factor`, a minecraft:villager, stands with the variant it declares (2 field(s))
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
execute store result score #var_factor dw.sys if entity @e[type=minecraft:villager,tag=dw_npc_factor,nbt={VillagerData:{profession:"minecraft:cartographer",type:"minecraft:savanna"}}]
assert score #var_factor dw.sys matches 1
