#> The Gallery: `carrier: one` at `obj/look-in-the-east-bay` reaches one of two players (spec-0018)
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
dummy dwc0p1 spawn
clear @s minecraft:water_bucket
clear @a[name=dwc0p1,limit=1] minecraft:water_bucket
scoreboard players set #party dw.o_look_in_the_east_bay 0
execute as @s run function gallery:complete_o_look_in_the_east_bay
execute store result score #pc_look_in_the_east_bay_0_a dw.sys run clear @s minecraft:water_bucket 0
execute store result score #pc_look_in_the_east_bay_0_b dw.sys run clear @a[name=dwc0p1,limit=1] minecraft:water_bucket 0
assert score #pc_look_in_the_east_bay_0_a dw.sys matches 1
assert score #pc_look_in_the_east_bay_0_b dw.sys matches 0
clear @s minecraft:water_bucket
dummy dwc0p1 leave
