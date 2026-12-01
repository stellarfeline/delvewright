#> The Gallery: a bonfire re-seat yields no declared drop where the body dies; only a kill does — binds 4 re-seated bodies: wave/muster, wave/lane, wave/yard-hen, actor/hall-moth
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
tag @p add dw_rsyn
kill @e[tag=dw_wave_muster]
scoreboard players set #wseat_muster dw.sys 0
kill @e[tag=dw_wave_lane]
kill @e[tag=dw_wave_yard_hen]
kill @e[tag=dw_actor_hall_moth]
execute at @a[tag=dw_rsyn,limit=1] positioned ~ -128 ~ run kill @e[tag=dw_unseen,distance=..1]
execute at @a[tag=dw_rsyn,limit=1] positioned ~ -128 ~ run kill @e[type=minecraft:item,distance=..3]
scoreboard players set #pn_muster dw.sys 1
function gallery:spawn_muster_party
function gallery:spawn_lane
function gallery:spawn_yard_hen
function gallery:spawn_actor_hall_moth
execute at @a[tag=dw_rsyn,limit=1] run tp @e[tag=dw_pup_hall_moth] ~ ~ ~
function gallery:unleash_hall_moth
execute at @a[tag=dw_rsyn,limit=1] positioned ~ -128 ~ run kill @e[tag=dw_unseen,distance=..1]
execute at @a[tag=dw_rsyn,limit=1] positioned ~ -128 ~ run kill @e[type=minecraft:item,distance=..3]
execute at @a[tag=dw_rsyn,limit=1] run tp @e[tag=dw_wave_muster] ~ ~ ~
execute at @a[tag=dw_rsyn,limit=1] run tp @e[tag=dw_wave_lane] ~ ~ ~
execute at @a[tag=dw_rsyn,limit=1] run tp @e[tag=dw_wave_yard_hen] ~ ~ ~
execute at @a[tag=dw_rsyn,limit=1] run tp @e[tag=dw_actor_hall_moth] ~ ~ ~
function gallery:bonfire_rest_0
execute at @a[tag=dw_rsyn,limit=1] positioned ~ -128 ~ run kill @e[tag=dw_unseen,distance=..1]
execute at @a[tag=dw_rsyn,limit=1] positioned ~ -128 ~ store result score #r_rsyn dw.sys if entity @e[type=minecraft:item,distance=..3]
assert score #r_rsyn dw.sys matches 0
execute at @a[tag=dw_rsyn,limit=1] positioned ~ -128 ~ run tp @e[tag=dw_wave_muster] ~ ~ ~
kill @e[tag=dw_wave_muster]
execute at @a[tag=dw_rsyn,limit=1] positioned ~ -128 ~ store result score #p_rsyn dw.sys if entity @e[type=minecraft:item,distance=..3]
assert score #p_rsyn dw.sys matches 1..
execute at @a[tag=dw_rsyn,limit=1] positioned ~ -128 ~ run kill @e[type=minecraft:item,distance=..3]
execute at @a[tag=dw_rsyn,limit=1] positioned ~ -128 ~ run tp @e[tag=dw_wave_lane] ~ ~ ~
kill @e[tag=dw_wave_lane]
execute at @a[tag=dw_rsyn,limit=1] positioned ~ -128 ~ store result score #p_rsyn dw.sys if entity @e[type=minecraft:item,distance=..3]
assert score #p_rsyn dw.sys matches 1..
execute at @a[tag=dw_rsyn,limit=1] positioned ~ -128 ~ run kill @e[type=minecraft:item,distance=..3]
execute at @a[tag=dw_rsyn,limit=1] positioned ~ -128 ~ run tp @e[tag=dw_wave_yard_hen] ~ ~ ~
kill @e[tag=dw_wave_yard_hen]
execute at @a[tag=dw_rsyn,limit=1] positioned ~ -128 ~ store result score #p_rsyn dw.sys if entity @e[type=minecraft:item,distance=..3]
assert score #p_rsyn dw.sys matches 1..
execute at @a[tag=dw_rsyn,limit=1] positioned ~ -128 ~ run kill @e[type=minecraft:item,distance=..3]
execute at @a[tag=dw_rsyn,limit=1] positioned ~ -128 ~ run tp @e[tag=dw_actor_hall_moth] ~ ~ ~
kill @e[tag=dw_actor_hall_moth]
execute at @a[tag=dw_rsyn,limit=1] positioned ~ -128 ~ store result score #p_rsyn dw.sys if entity @e[type=minecraft:item,distance=..3]
assert score #p_rsyn dw.sys matches 1..
execute at @a[tag=dw_rsyn,limit=1] positioned ~ -128 ~ run kill @e[type=minecraft:item,distance=..3]
kill @e[tag=dw_wave_muster]
scoreboard players set #wseat_muster dw.sys 0
tag @a[tag=dw_rsyn,limit=1] remove dw_rsyn
