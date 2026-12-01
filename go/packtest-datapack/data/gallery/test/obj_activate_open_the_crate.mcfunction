#> The Gallery: activating objective `obj/open-the-crate` places its own affordance
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
setblock 521 66 147 minecraft:barrel[facing=up,open=false]
scoreboard players set #placed dw.sys 1
item replace block 521 66 147 container.0 with minecraft:air
execute store success score #fx0_open_the_crate dw.sys if items block 521 66 147 container.0 minecraft:cod[custom_data~{dw_collect:"obj/open-the-crate"}]
assert score #fx0_open_the_crate dw.sys matches 0
function gallery:activate_o_open_the_crate
execute store success score #fx1_open_the_crate dw.sys if items block 521 66 147 container.0 minecraft:cod[custom_data~{dw_collect:"obj/open-the-crate"}]
assert score #fx1_open_the_crate dw.sys matches 1
