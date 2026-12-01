#> The Gallery: interact `obj/open-the-bay-door`'s block stands in every state, and its click box stands aside only inside its window
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
tag @p add dw_t_iclr
assert block 27 67 26 minecraft:spruce_door
execute store result score #before_iclr dw.sys if entity @e[type=minecraft:interaction,tag=dw_i_open_the_bay_door]
assert score #before_iclr dw.sys matches 1
function gallery:activate_o_open_the_bay_door
execute store result score #open_iclr dw.sys if entity @e[type=minecraft:interaction,tag=dw_i_open_the_bay_door]
assert score #open_iclr dw.sys matches 0
scoreboard players set #party dw.o_open_the_bay_door 0
execute as @a[tag=dw_t_iclr,limit=1] run function gallery:complete_o_open_the_bay_door
assert block 27 67 26 minecraft:spruce_door
execute store result score #after_iclr dw.sys if entity @e[type=minecraft:interaction,tag=dw_i_open_the_bay_door]
assert score #after_iclr dw.sys matches 0
