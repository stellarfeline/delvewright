#> The Gallery: the `minecraft:item_frame` `second_seal_frame` is summoned and filled as the engine owns it (spec-0111)
# @environment gallery:solo/holder_second_seal_frame
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
function gallery:holder_second_seal_frame
scoreboard players set #hn_second_seal_frame dw.sys 0
execute store result score #hn_second_seal_frame dw.sys if entity @e[tag=dw_holder_second_seal_frame]
assert score #hn_second_seal_frame dw.sys matches 1
scoreboard players set #hf0_second_seal_frame dw.sys 0
execute store success score #hf0_second_seal_frame dw.sys if entity @e[tag=dw_holder_second_seal_frame,nbt={ItemDropChance:1.0f}]
assert score #hf0_second_seal_frame dw.sys matches 1
scoreboard players set #hb_second_seal_frame dw.sys 0
execute store success score #hb_second_seal_frame dw.sys if items entity @e[tag=dw_holder_second_seal_frame,limit=1] contents *
item replace entity @e[tag=dw_holder_second_seal_frame,limit=1] contents with minecraft:air
function gallery:tick
scoreboard players set #hz_second_seal_frame dw.sys 0
execute store success score #hz_second_seal_frame dw.sys if entity @e[tag=dw_holder_second_seal_frame,nbt={Fixed:1b,Invulnerable:1b}]
assert score #hz_second_seal_frame dw.sys matches 1
execute if score #hb_second_seal_frame dw.sys matches 1 run item replace entity @e[tag=dw_holder_second_seal_frame,limit=1] contents with minecraft:paper[custom_name={"fallback":"Hall Seal","italic":false,"translate":"delve.gallery.obj.near-hall.take-the-second-seal.item_name"},custom_data={dw_collect:"obj/take-the-second-seal"}] 1
execute if score #hb_second_seal_frame dw.sys matches 1 run data merge entity @e[tag=dw_holder_second_seal_frame,limit=1] {Fixed:0b,Invulnerable:0b}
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
