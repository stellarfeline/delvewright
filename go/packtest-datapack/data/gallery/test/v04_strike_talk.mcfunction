#> The Gallery: attack-then-talk — NPC `npc/warden`'s hitbox is the only click target at its anchor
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
execute store result score #one_stlk dw.sys if entity @e[type=minecraft:interaction,tag=dw_trig_skip_the_label]
assert score #one_stlk dw.sys matches 1
execute store result score #orph_stlk dw.sys if entity @e[type=minecraft:interaction,tag=dw_trig_skip_the_label,tag=!dw_npc_warden]
assert score #orph_stlk dw.sys matches 0
data modify entity @e[type=minecraft:interaction,tag=dw_npc_warden,limit=1] attack set value {player:[I;0,0,0,0],timestamp:1L}
execute store result score #one2_stlk dw.sys if entity @e[type=minecraft:interaction,tag=dw_npc_warden]
assert score #one2_stlk dw.sys matches 1
execute store result score #orph2_stlk dw.sys if entity @e[type=minecraft:interaction,tag=dw_trig_skip_the_label,tag=!dw_npc_warden]
assert score #orph2_stlk dw.sys matches 0
execute as @e[type=minecraft:interaction,tag=dw_npc_warden] run data remove entity @s attack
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
