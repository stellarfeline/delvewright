#> The Gallery: timed gate `timed-gate/inner-door` stays open once disarmed
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
scoreboard players set #tgdis_inner_door dw.sys 0
fill 19 67 15 20 69 15 minecraft:iron_bars
function gallery:tgate_open_inner_door
function gallery:tgate_close_inner_door
execute store success score #tgd_armed_inner_door dw.sys if block 19 67 15 minecraft:iron_bars
assert score #tgd_armed_inner_door dw.sys matches 1
function gallery:tgate_disarm_inner_door
execute store success score #tgd_jam_inner_door dw.sys if block 19 67 15 minecraft:air
assert score #tgd_jam_inner_door dw.sys matches 1
assert score #tgdis_inner_door dw.sys matches 1
function gallery:tgate_close_inner_door
execute store success score #tgd_c1_inner_door dw.sys if block 19 67 15 minecraft:air
assert score #tgd_c1_inner_door dw.sys matches 1
function gallery:tgate_open_inner_door
execute store success score #tgd_o1_inner_door dw.sys if block 19 67 15 minecraft:air
assert score #tgd_o1_inner_door dw.sys matches 1
function gallery:tgate_close_inner_door
execute store success score #tgd_c2_inner_door dw.sys if block 19 67 15 minecraft:air
assert score #tgd_c2_inner_door dw.sys matches 1
function gallery:tgate_open_inner_door
execute store success score #tgd_o2_inner_door dw.sys if block 19 67 15 minecraft:air
assert score #tgd_o2_inner_door dw.sys matches 1
function gallery:tgate_close_inner_door
execute store success score #tgd_c3_inner_door dw.sys if block 19 67 15 minecraft:air
assert score #tgd_c3_inner_door dw.sys matches 1
function gallery:tgate_open_inner_door
execute store success score #tgd_o3_inner_door dw.sys if block 19 67 15 minecraft:air
assert score #tgd_o3_inner_door dw.sys matches 1
