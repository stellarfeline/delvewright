#> The Gallery: activating objective `obj/take-the-seal` places its own affordance
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
item replace entity @e[tag=dw_holder_seal_frame,limit=1] contents with minecraft:air
execute store success score #fx0_take_the_seal dw.sys if items entity @e[tag=dw_holder_seal_frame,limit=1] contents minecraft:paper[custom_data~{dw_collect:"obj/take-the-seal"}]
assert score #fx0_take_the_seal dw.sys matches 0
function gallery:activate_o_take_the_seal
execute store success score #fx1_take_the_seal dw.sys if items entity @e[tag=dw_holder_seal_frame,limit=1] contents minecraft:paper[custom_data~{dw_collect:"obj/take-the-seal"}]
assert score #fx1_take_the_seal dw.sys matches 1
