#> The Gallery: despawn-npc `npc/factor` removes body + hitbox, unseen
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
kill @e[tag=dw_npc_curator]
kill @e[tag=dw_npc_warden]
kill @e[tag=dw_npc_factor]
kill @e[tag=dw_npc_marshal]
kill @e[tag=dw_npc_copyist]
kill @e[tag=dw_npc_groom]
function gallery:setup_finish
kill @e[tag=dw_npc,tag=dw_npc_factor]
summon minecraft:villager 23.5 67.0 9.5 {UUID:[I;1146552320,1970172773,1701707776,1],NoAI:1b,Invulnerable:1b,Silent:1b,PersistenceRequired:1b,NoGravity:1b,Rotation:[90f,0f],Tags:["dw_npc","dw_npc_factor","dw_watch"],CustomName:{fallback:"The Factor",translate:"delve.gallery.npc.factor.name"},CustomNameVisible:1b,VillagerData:{profession:"minecraft:cartographer",type:"minecraft:savanna",level:1}}
execute store result score #before_ndsp dw.sys if entity @e[tag=dw_npc_factor]
assert score #before_ndsp dw.sys matches 2
function gallery:despawn_npc_factor
execute store result score #after_ndsp dw.sys if entity @e[tag=dw_npc_factor]
assert score #after_ndsp dw.sys matches 0
execute store success score #usn_now_factor dw.sys if data entity 44570000-756e-7365-656e-000000000001 {Health:0.0f}
assert score #usn_now_factor dw.sys matches 0
await delay 4t
execute store success score #usn_now_factor dw.sys if data entity 44570000-756e-7365-656e-000000000001 {Health:0.0f}
assert score #usn_now_factor dw.sys matches 0
await data entity 44570000-756e-7365-656e-000000000001 {Health:0.0f}
execute store result score #usn_y_factor dw.sys run data get entity 44570000-756e-7365-656e-000000000001 Pos[1]
assert score #usn_y_factor dw.sys matches ..-127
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
