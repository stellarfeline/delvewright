#> The Gallery: a collapse deletes its region and drops it as falling blocks (spec-0022)
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
execute store result score #cbase dw.sys if entity @e[type=minecraft:falling_block]
function gallery:collapse_2c76c406de656a5d
execute store result score #cpost dw.sys if entity @e[type=minecraft:falling_block]
scoreboard players operation #cpost dw.sys -= #cbase dw.sys
assert score #cpost dw.sys matches 16..
assert block 24 71 19 minecraft:air
assert block 25 71 19 minecraft:air
assert block 24 71 20 minecraft:air
assert block 25 71 20 minecraft:air
assert block 24 71 21 minecraft:air
assert block 25 71 21 minecraft:air
assert block 24 71 22 minecraft:air
assert block 25 71 22 minecraft:air
assert block 24 71 23 minecraft:air
assert block 25 71 23 minecraft:air
assert block 24 71 24 minecraft:air
assert block 25 71 24 minecraft:air
assert block 24 71 25 minecraft:air
assert block 25 71 25 minecraft:air
assert block 27 71 25 minecraft:air
assert block 28 71 25 minecraft:air
