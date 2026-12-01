#> The Gallery: `/trigger dw.cam` stamps a spectator's eye inside a block, and refuses nothing (spec-0069)
# @dummy
# @timeout 100

scoreboard players reset @s
gamemode spectator @s
tp @s 0.5 300 0.5 -90 -30
await delay 2t
gamemode spectator @s
setblock 0 301 0 minecraft:stone
tp @s 0.5 300 0.5 -90 -30
scoreboard players set @s dw.cam 7
execute at @s run function gallery:creator/camera/cam
execute store success score #cwl_stamp dw.cm if data storage gallery:camera {slot:7,yaw:-9000,pitch:-3000,in:"block"}
assert score #cwl_stamp dw.cm matches 1
execute store result score #cwl_wx dw.cm run data get entity @s Pos[0] 1000
execute store result score #cwl_gx dw.cm run data get storage gallery:camera x
scoreboard players operation #cwl_gx dw.cm -= #cwl_wx dw.cm
assert score #cwl_gx dw.cm matches -1..1
execute store result score #cwl_wy dw.cm run data get entity @s Pos[1] 1000
scoreboard players add #cwl_wy dw.cm 1620
execute store result score #cwl_gy dw.cm run data get storage gallery:camera y
scoreboard players operation #cwl_gy dw.cm -= #cwl_wy dw.cm
assert score #cwl_gy dw.cm matches -1..1
execute store result score #cwl_wz dw.cm run data get entity @s Pos[2] 1000
execute store result score #cwl_gz dw.cm run data get storage gallery:camera z
scoreboard players operation #cwl_gz dw.cm -= #cwl_wz dw.cm
assert score #cwl_gz dw.cm matches -1..1
setblock 0 301 0 minecraft:air
gamemode adventure @s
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
