#> The Gallery: actor `actor/destrier`, a minecraft:horse, stands with the variant it declares (1 field(s))
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
kill @e[tag=dw_actor_destrier]
function gallery:spawn_actor_destrier
execute store result score #var_destrier dw.sys if entity @e[type=minecraft:horse,tag=dw_pup_destrier,nbt={Variant:772}]
assert score #var_destrier dw.sys matches 1
