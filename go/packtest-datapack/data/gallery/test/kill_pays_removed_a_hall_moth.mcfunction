#> The Gallery: no removal the compiler performs on actor `actor/hall-moth` pays its `on_kill` (spec-0074 §3)
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
tag @p add dw_t_kp_a_hall_moth
kill @e[tag=dw_wave_muster]
scoreboard players set #wseat_muster dw.sys 0
kill @e[tag=dw_wave_lane]
kill @e[tag=dw_wave_yard_hen]
kill @e[tag=dw_actor_hall_moth]
kill @e[tag=dw_actor_rafter_spider]
kill @e[tag=dw_actor_the_sleeper]
kill @e[tag=dw_actor_hall_moth]
scoreboard players set #kf_a_hall_moth dw.sys 0
kill @e[tag=dw_actor_hall_moth]
function gallery:spawn_actor_hall_moth
function gallery:unleash_hall_moth
execute store result score #kpr_a_hall_moth dw.sys if entity @e[tag=dw_actor_hall_moth,nbt=!{Health:0.0f}]
assert score #kpr_a_hall_moth dw.sys matches 1..
tag @e[tag=dw_actor_hall_moth,nbt=!{Health:0.0f}] add dw_kpr_a_hall_moth
execute at @a[tag=dw_t_kp_a_hall_moth,limit=1] run tp @e[tag=dw_actor_hall_moth,nbt=!{Health:0.0f}] ~ ~ ~
function gallery:bonfire_rest_0
execute at @a[tag=dw_t_kp_a_hall_moth,limit=1] positioned ~ -128 ~ store result score #kpu_a_hall_moth dw.sys if entity @e[tag=dw_unseen,distance=..1,nbt=!{Health:0.0f}]
assert score #kpu_a_hall_moth dw.sys matches 1..
execute at @a[tag=dw_t_kp_a_hall_moth,limit=1] positioned ~ -128 ~ run kill @e[tag=dw_unseen,distance=..1]
execute at @a[tag=dw_t_kp_a_hall_moth,limit=1] positioned ~ -128 ~ store result score #kpu_a_hall_moth dw.sys if entity @e[tag=dw_unseen,distance=..1,nbt=!{Health:0.0f}]
assert score #kpu_a_hall_moth dw.sys matches 0
execute store result score #kpr_a_hall_moth dw.sys if entity @e[tag=dw_kpr_a_hall_moth,nbt=!{Health:0.0f}]
assert score #kpr_a_hall_moth dw.sys matches 0
assert score #kf_a_hall_moth dw.sys matches 0
kill @e[tag=dw_actor_hall_moth]
function gallery:spawn_actor_hall_moth
function gallery:unleash_hall_moth
execute store result score #kpr_a_hall_moth dw.sys if entity @e[tag=dw_actor_hall_moth,nbt=!{Health:0.0f}]
assert score #kpr_a_hall_moth dw.sys matches 1..
tag @e[tag=dw_actor_hall_moth,nbt=!{Health:0.0f}] add dw_kpr_a_hall_moth
execute at @a[tag=dw_t_kp_a_hall_moth,limit=1] run tp @e[tag=dw_actor_hall_moth,nbt=!{Health:0.0f}] ~ ~ ~
execute as @e[tag=dw_actor_hall_moth] run data merge entity @s {drop_chances:{mainhand:0.0f,offhand:0.0f,head:0.0f,chest:0.0f,legs:0.0f,feet:0.0f,body:0.0f,saddle:0.0f},DeathLootTable:"minecraft:empty"}
kill @e[tag=dw_actor_hall_moth]
execute store result score #kpr_a_hall_moth dw.sys if entity @e[tag=dw_kpr_a_hall_moth,nbt=!{Health:0.0f}]
assert score #kpr_a_hall_moth dw.sys matches 0
assert score #kf_a_hall_moth dw.sys matches 0
kill @e[tag=dw_actor_hall_moth]
function gallery:spawn_actor_hall_moth
function gallery:unleash_hall_moth
execute store result score #kpr_a_hall_moth dw.sys if entity @e[tag=dw_actor_hall_moth,nbt=!{Health:0.0f}]
assert score #kpr_a_hall_moth dw.sys matches 1..
tag @e[tag=dw_actor_hall_moth,nbt=!{Health:0.0f}] add dw_kpr_a_hall_moth
execute at @a[tag=dw_t_kp_a_hall_moth,limit=1] run tp @e[tag=dw_actor_hall_moth,nbt=!{Health:0.0f}] ~ ~ ~
execute as @e[tag=dw_actor_hall_moth] run data merge entity @s {drop_chances:{mainhand:0.0f,offhand:0.0f,head:0.0f,chest:0.0f,legs:0.0f,feet:0.0f,body:0.0f,saddle:0.0f},DeathLootTable:"minecraft:empty"}
execute if entity @e[tag=dw_actor_hall_moth] run schedule function gallery:unseen_sweep 5t replace
execute as @e[tag=dw_actor_hall_moth] on passengers run ride @s dismount
execute as @e[tag=dw_actor_hall_moth] at @s run tp @s ~ -128 ~
execute as @e[tag=dw_actor_hall_moth] run data merge entity @s {Tags:["dw_unseen"],NoGravity:1b,NoAI:1b,Silent:1b}
execute at @a[tag=dw_t_kp_a_hall_moth,limit=1] positioned ~ -128 ~ store result score #kpu_a_hall_moth dw.sys if entity @e[tag=dw_unseen,distance=..1,nbt=!{Health:0.0f}]
assert score #kpu_a_hall_moth dw.sys matches 1..
execute at @a[tag=dw_t_kp_a_hall_moth,limit=1] positioned ~ -128 ~ run kill @e[tag=dw_unseen,distance=..1]
execute at @a[tag=dw_t_kp_a_hall_moth,limit=1] positioned ~ -128 ~ store result score #kpu_a_hall_moth dw.sys if entity @e[tag=dw_unseen,distance=..1,nbt=!{Health:0.0f}]
assert score #kpu_a_hall_moth dw.sys matches 0
execute store result score #kpr_a_hall_moth dw.sys if entity @e[tag=dw_kpr_a_hall_moth,nbt=!{Health:0.0f}]
assert score #kpr_a_hall_moth dw.sys matches 0
assert score #kf_a_hall_moth dw.sys matches 0
kill @e[tag=dw_actor_hall_moth]
kill @e[tag=dw_wave_muster]
scoreboard players set #wseat_muster dw.sys 0
kill @e[tag=dw_wave_lane]
kill @e[tag=dw_wave_yard_hen]
kill @e[tag=dw_actor_hall_moth]
kill @e[tag=dw_actor_rafter_spider]
kill @e[tag=dw_actor_the_sleeper]
tag @a[tag=dw_t_kp_a_hall_moth,limit=1] remove dw_t_kp_a_hall_moth
