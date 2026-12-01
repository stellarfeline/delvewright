#> The Gallery: timed gate `timed-gate/side-door` alternates its region (spec-0016 §4)
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
fill 24 67 15 25 69 15 minecraft:iron_bars
execute store success score #tg_sealed_side_door dw.sys if block 24 67 15 minecraft:iron_bars
assert score #tg_sealed_side_door dw.sys matches 1
function gallery:tgate_open_side_door
execute store success score #tg_open_side_door dw.sys if block 24 67 15 minecraft:air
assert score #tg_open_side_door dw.sys matches 1
function gallery:tgate_close_side_door
execute store success score #tg_shut_side_door dw.sys if block 24 67 15 minecraft:iron_bars
assert score #tg_shut_side_door dw.sys matches 1
