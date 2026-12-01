#> The Gallery: timed gate `timed-gate/inner-door` alternates its region (spec-0016 §4)
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
fill 19 67 15 20 69 15 minecraft:iron_bars
scoreboard players set #tgdis_inner_door dw.sys 0
execute store success score #tg_sealed_inner_door dw.sys if block 19 67 15 minecraft:iron_bars
assert score #tg_sealed_inner_door dw.sys matches 1
function gallery:tgate_open_inner_door
execute store success score #tg_open_inner_door dw.sys if block 19 67 15 minecraft:air
assert score #tg_open_inner_door dw.sys matches 1
function gallery:tgate_close_inner_door
execute store success score #tg_shut_inner_door dw.sys if block 19 67 15 minecraft:iron_bars
assert score #tg_shut_inner_door dw.sys matches 1
