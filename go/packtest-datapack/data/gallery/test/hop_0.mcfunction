#> The Gallery: the hop of npc `npc/curator` rises 1.251953125 block(s) and lands where it stood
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
scoreboard players set #mrun_curator_pedestal dw.sys 0
execute store result score #hopb0 dw.sys run data get entity @e[tag=dw_npc_curator,tag=dw_npc,limit=1] Pos[1] 1024
execute unless score #mrun_curator_pedestal dw.sys matches 1 as @e[tag=dw_npc_curator,tag=dw_npc,limit=1] unless score @s dw.hop matches 1.. run function gallery:hop_start_1
scoreboard players set #hopt0 dw.sys 0
execute as @e[tag=dw_npc_curator,tag=dw_npc,limit=1] if score @s dw.hop matches 12 run scoreboard players set #hopt0 dw.sys 1
assert score #hopt0 dw.sys matches 1
function gallery:hop_tick
function gallery:hop_tick
function gallery:hop_tick
function gallery:hop_tick
function gallery:hop_tick
function gallery:hop_tick
execute store result score #hopy0 dw.sys run data get entity @e[tag=dw_npc_curator,tag=dw_npc,limit=1] Pos[1] 1024
scoreboard players operation #hopy0 dw.sys -= #hopb0 dw.sys
assert score #hopy0 dw.sys matches 1282
data merge entity @e[tag=dw_npc_curator,tag=dw_npc,limit=1] {pose:"crouching"}
data merge entity @e[tag=dw_npc_curator,tag=dw_npc,limit=1] {pose:"standing"}
function gallery:hop_tick
function gallery:hop_tick
function gallery:hop_tick
function gallery:hop_tick
function gallery:hop_tick
function gallery:hop_tick
execute store result score #hopy0 dw.sys run data get entity @e[tag=dw_npc_curator,tag=dw_npc,limit=1] Pos[1] 1024
scoreboard players operation #hopy0 dw.sys -= #hopb0 dw.sys
assert score #hopy0 dw.sys matches 0
scoreboard players set #hopl0 dw.sys 0
execute as @e[tag=dw_npc_curator,tag=dw_npc,limit=1] if score @s dw.hop matches 0 run scoreboard players set #hopl0 dw.sys 1
assert score #hopl0 dw.sys matches 1
kill @e[tag=dw_npc_curator]
kill @e[tag=dw_npc_warden]
kill @e[tag=dw_npc_factor]
kill @e[tag=dw_npc_marshal]
kill @e[tag=dw_npc_copyist]
kill @e[tag=dw_npc_groom]
function gallery:setup_finish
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
