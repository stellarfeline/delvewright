#> The Gallery: trap `trap/plate` fires its dispenser by command, one round per call, and an empty dispenser fires nothing (spec-0146)
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
setblock 15 67 30 minecraft:dispenser[facing=north,triggered=false]
scoreboard players set #placed dw.sys 1
setblock 15 67 30 minecraft:dispenser[facing=north]
item replace block 15 67 30 container.0 with minecraft:arrow 1
execute store result score #tfire_b1 dw.sys if entity @e[type=minecraft:arrow,x=15.500000,y=67.600000,z=29.800000,distance=..1]
function gallery:trap_fire_plate
execute store result score #tfire_a1 dw.sys if entity @e[type=minecraft:arrow,x=15.500000,y=67.600000,z=29.800000,distance=..1]
scoreboard players operation #tfire_a1 dw.sys -= #tfire_b1 dw.sys
assert score #tfire_a1 dw.sys matches 1
execute store result score #tfire_n1 dw.sys run data get block 15 67 30 Items[0].count
assert score #tfire_n1 dw.sys matches 0
execute store result score #tfire_b2 dw.sys if entity @e[type=minecraft:arrow,x=15.500000,y=67.600000,z=29.800000,distance=..1]
function gallery:trap_fire_plate
execute store result score #tfire_a2 dw.sys if entity @e[type=minecraft:arrow,x=15.500000,y=67.600000,z=29.800000,distance=..1]
scoreboard players operation #tfire_a2 dw.sys -= #tfire_b2 dw.sys
assert score #tfire_a2 dw.sys matches 0
execute store result score #tfire_n2 dw.sys run data get block 15 67 30 Items[0].count
assert score #tfire_n2 dw.sys matches 0
