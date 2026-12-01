#> The Gallery: a rest re-seats the undefeated elite `actor/hall-moth` at its origin, and never resurrects a defeated one (spec-0016 §1)
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
tag @p add dw_rsua
kill @e[tag=dw_wave_muster]
scoreboard players set #wseat_muster dw.sys 0
kill @e[tag=dw_actor_hall_moth]
kill @e[tag=dw_rsua_brand]
function gallery:spawn_actor_hall_moth
function gallery:unleash_hall_moth
execute store result score #n_rsua dw.sys if entity @e[tag=dw_actor_hall_moth]
assert score #n_rsua dw.sys matches 1
execute store result score #q_rsua dw.sys if entity @e[tag=dw_pup_hall_moth]
assert score #q_rsua dw.sys matches 0
execute at @a[tag=dw_rsua,limit=1] run tp @e[tag=dw_actor_hall_moth] ~ ~ ~
execute as @e[tag=dw_actor_hall_moth,limit=1] store result entity @s Health float 0.005 run attribute @s minecraft:max_health get 100
tag @e[tag=dw_actor_hall_moth] add dw_rsua_brand
function gallery:bonfire_rest_0
execute store result score #a_rsua dw.sys if entity @e[tag=dw_actor_hall_moth]
assert score #a_rsua dw.sys matches 1
execute store result score #b_rsua dw.sys if entity @e[tag=dw_rsua_brand]
assert score #b_rsua dw.sys matches 0
execute positioned 25.5 67.0 22.5 store result score #d_rsua dw.sys if entity @e[tag=dw_actor_hall_moth,distance=..2]
assert score #d_rsua dw.sys matches 1
execute store result score #c_rsua dw.sys if entity @e[tag=dw_pup_hall_moth]
assert score #c_rsua dw.sys matches 0
kill @e[tag=dw_actor_hall_moth]
function gallery:bonfire_rest_0
execute store result score #k_rsua dw.sys if entity @e[tag=dw_actor_hall_moth]
assert score #k_rsua dw.sys matches 0
kill @e[tag=dw_actor_hall_moth]
kill @e[tag=dw_wave_muster]
scoreboard players set #wseat_muster dw.sys 0
tag @a[tag=dw_rsua,limit=1] remove dw_rsua
