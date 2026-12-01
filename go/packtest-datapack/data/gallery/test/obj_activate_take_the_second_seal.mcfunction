#> The Gallery: activating objective `obj/take-the-second-seal` places its own affordance
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
item replace entity @e[tag=dw_holder_second_seal_frame,limit=1] contents with minecraft:air
execute store success score #fx0_take_the_second_seal dw.sys if items entity @e[tag=dw_holder_second_seal_frame,limit=1] contents minecraft:paper[custom_data~{dw_collect:"obj/take-the-second-seal"}]
assert score #fx0_take_the_second_seal dw.sys matches 0
function gallery:activate_o_take_the_second_seal
execute store success score #fx1_take_the_second_seal dw.sys if items entity @e[tag=dw_holder_second_seal_frame,limit=1] contents minecraft:paper[custom_data~{dw_collect:"obj/take-the-second-seal"}]
assert score #fx1_take_the_second_seal dw.sys matches 1
