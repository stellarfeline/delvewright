#> The Gallery: shortcut `shortcut/side-door` opens its gate, permanently (spec-0016 §2)
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
scoreboard players set #sc_side_door dw.sys 0
fill 14 67 15 15 69 15 minecraft:iron_bars
execute store success score #sb_scut dw.sys if block 14 67 15 minecraft:iron_bars
assert score #sb_scut dw.sys matches 1
function gallery:shortcut_open_side_door
execute store success score #sa_scut dw.sys if block 14 67 15 minecraft:air
assert score #sa_scut dw.sys matches 1
assert score #sc_side_door dw.sys matches 1
function gallery:shortcut_open_side_door
execute store success score #sp_scut dw.sys if block 14 67 15 minecraft:air
assert score #sp_scut dw.sys matches 1
