#> The Gallery: `carrier: one` at `obj/look-in-the-west-bay` reaches one of two players (spec-0018)
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
dummy dwc1p1 spawn
clear @s minecraft:trial_key
clear @a[name=dwc1p1,limit=1] minecraft:trial_key
scoreboard players set #party dw.o_look_in_the_west_bay 0
execute as @s run function gallery:complete_o_look_in_the_west_bay
execute store result score #pc_look_in_the_west_bay_0_a dw.sys run clear @s minecraft:trial_key 0
execute store result score #pc_look_in_the_west_bay_0_b dw.sys run clear @a[name=dwc1p1,limit=1] minecraft:trial_key 0
assert score #pc_look_in_the_west_bay_0_a dw.sys matches 1
assert score #pc_look_in_the_west_bay_0_b dw.sys matches 0
clear @s minecraft:trial_key
dummy dwc1p1 leave
