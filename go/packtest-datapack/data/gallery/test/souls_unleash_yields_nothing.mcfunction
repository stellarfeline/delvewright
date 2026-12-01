#> The Gallery: the unleash yields no declared drop where the caged body dies; only a kill does — binds 1 unleashed body: actor/hall-moth
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
tag @p add dw_usyn
kill @e[tag=dw_actor_hall_moth]
execute at @a[tag=dw_usyn,limit=1] positioned ~ -128 ~ run kill @e[tag=dw_unseen,distance=..1]
execute at @a[tag=dw_usyn,limit=1] positioned ~ -128 ~ run kill @e[type=minecraft:item,distance=..3]
function gallery:spawn_actor_hall_moth
execute at @a[tag=dw_usyn,limit=1] run tp @e[tag=dw_pup_hall_moth] ~ ~ ~
function gallery:unleash_hall_moth
execute at @a[tag=dw_usyn,limit=1] positioned ~ -128 ~ run kill @e[tag=dw_unseen,distance=..1]
execute at @a[tag=dw_usyn,limit=1] positioned ~ -128 ~ store result score #u_usyn dw.sys if entity @e[type=minecraft:item,distance=..3]
assert score #u_usyn dw.sys matches 0
execute at @a[tag=dw_usyn,limit=1] positioned ~ -128 ~ run tp @e[tag=dw_actor_hall_moth] ~ ~ ~
kill @e[tag=dw_actor_hall_moth]
execute at @a[tag=dw_usyn,limit=1] positioned ~ -128 ~ run kill @e[type=minecraft:item,distance=..3]
function gallery:spawn_actor_hall_moth
execute at @a[tag=dw_usyn,limit=1] positioned ~ -128 ~ run tp @e[tag=dw_pup_hall_moth] ~ ~ ~
kill @e[tag=dw_pup_hall_moth]
execute at @a[tag=dw_usyn,limit=1] positioned ~ -128 ~ store result score #p_usyn dw.sys if entity @e[type=minecraft:item,distance=..3]
assert score #p_usyn dw.sys matches 1..
execute at @a[tag=dw_usyn,limit=1] positioned ~ -128 ~ run kill @e[type=minecraft:item,distance=..3]
tag @a[tag=dw_usyn,limit=1] remove dw_usyn
