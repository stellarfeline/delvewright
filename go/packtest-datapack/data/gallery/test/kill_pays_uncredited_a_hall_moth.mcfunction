#> The Gallery: actor `actor/hall-moth` dying with no player credited pays nothing, and the fight still clears (spec-0074 §3)
# @environment gallery:solo/kill_pays_uncredited_a_hall_moth
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
tag @p add dw_t_kp_a_hall_moth
kill @e[tag=dw_actor_hall_moth]
scoreboard players set #kf_a_hall_moth dw.sys 0
function gallery:spawn_actor_hall_moth
function gallery:unleash_hall_moth
execute as @e[tag=dw_actor_hall_moth,nbt=!{Health:0.0f}] run damage @s 1000 minecraft:generic
function gallery:tick
assert score #kf_a_hall_moth dw.sys matches 0
kill @e[tag=dw_actor_hall_moth]
tag @a[tag=dw_t_kp_a_hall_moth,limit=1] remove dw_t_kp_a_hall_moth
# The pressables this template's drive may have written, laid back.
setblock 15 67 9 minecraft:stone_button[face=floor,facing=north]
setblock 20 67 9 minecraft:bell[attachment=floor,facing=south]
setblock 27 67 26 minecraft:spruce_door[facing=north,half=lower,hinge=left,open=false]
setblock 27 68 26 minecraft:spruce_door[facing=north,half=upper,hinge=left,open=false]
setblock 29 67 22 minecraft:chest[facing=west]
setblock 521 65 150 minecraft:lever[face=wall,facing=west,powered=false]
setblock 14 67 9 minecraft:stone_button[face=floor,facing=north]
setblock 7 67 9 minecraft:smooth_stone_slab[type=bottom]
setblock 13 69 21 minecraft:lever[face=floor,facing=north]
setblock 2 68 29 minecraft:lever[face=floor,facing=north]
setblock 23 67 1 minecraft:oak_button[face=floor,facing=south]
setblock 21 67 1 minecraft:stone_button[face=floor,facing=south]
setblock 19 67 1 minecraft:lever[face=floor,facing=south]
setblock 17 67 1 minecraft:lever[face=floor,facing=north,powered=false]
setblock 5 67 26 minecraft:oak_button[face=floor,facing=west]
setblock 7 67 9 minecraft:smooth_stone_slab[type=bottom]
setblock 14 67 27 minecraft:stone_button[face=floor,facing=north]
setblock 5 67 9 minecraft:campfire[facing=north,lit=true,signal_fire=false,waterlogged=false]
setblock 26 67 9 minecraft:oak_button[face=floor,facing=north]
setblock 13 67 27 minecraft:lever[face=floor,facing=north,powered=false]
setblock 12 67 27 minecraft:stone_button[face=floor,facing=north]
