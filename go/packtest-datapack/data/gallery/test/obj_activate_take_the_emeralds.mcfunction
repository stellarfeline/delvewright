#> The Gallery: activating objective `obj/take-the-emeralds` places its own affordance
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
setblock 16 67 9 minecraft:chest[facing=north,type=single]
scoreboard players set #placed dw.sys 1
item replace block 16 67 9 container.11 with minecraft:air
execute store success score #fx0_take_the_emeralds dw.sys if items block 16 67 9 container.11 minecraft:emerald[custom_data~{dw_collect:"obj/take-the-emeralds"}]
assert score #fx0_take_the_emeralds dw.sys matches 0
function gallery:activate_o_take_the_emeralds
execute store success score #fx1_take_the_emeralds dw.sys if items block 16 67 9 container.11 minecraft:emerald[custom_data~{dw_collect:"obj/take-the-emeralds"}]
assert score #fx1_take_the_emeralds dw.sys matches 1
