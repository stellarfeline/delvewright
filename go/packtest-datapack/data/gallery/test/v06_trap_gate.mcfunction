#> The Gallery: trap `trap/wire` is physically disarmed while its gate is shut, on every term (spec-0011)
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
scoreboard players set #party dw.f_read_the_label 1
scoreboard players set #party dw.f_hall_sealed 0
scoreboard players set #party dw.f_hall_sealed 0
scoreboard players set #party dw.s_labels_read 100
function gallery:trap_gate_init
execute store success score #tgate_1 dw.sys if block 5 67 22 minecraft:air
assert score #tgate_1 dw.sys matches 0
scoreboard players set #party dw.f_read_the_label 0
function gallery:trap_gate_init
execute store success score #tgate_2 dw.sys if block 5 67 22 minecraft:air
assert score #tgate_2 dw.sys matches 1
scoreboard players set #party dw.f_read_the_label 1
function gallery:trap_gate_init
execute store success score #tgate_3 dw.sys if block 5 67 22 minecraft:air
assert score #tgate_3 dw.sys matches 0
scoreboard players set #party dw.f_hall_sealed 1
function gallery:trap_gate_init
execute store success score #tgate_4 dw.sys if block 5 67 22 minecraft:air
assert score #tgate_4 dw.sys matches 1
scoreboard players set #party dw.f_hall_sealed 0
function gallery:trap_gate_init
execute store success score #tgate_5 dw.sys if block 5 67 22 minecraft:air
assert score #tgate_5 dw.sys matches 0
scoreboard players set #party dw.f_hall_sealed 1
function gallery:trap_gate_init
execute store success score #tgate_6 dw.sys if block 5 67 22 minecraft:air
assert score #tgate_6 dw.sys matches 1
scoreboard players set #party dw.f_hall_sealed 0
function gallery:trap_gate_init
execute store success score #tgate_7 dw.sys if block 5 67 22 minecraft:air
assert score #tgate_7 dw.sys matches 0
scoreboard players set #party dw.s_labels_read 99
function gallery:trap_gate_init
execute store success score #tgate_8 dw.sys if block 5 67 22 minecraft:air
assert score #tgate_8 dw.sys matches 1
scoreboard players set #party dw.s_labels_read 100
function gallery:trap_gate_init
execute store success score #tgate_9 dw.sys if block 5 67 22 minecraft:air
assert score #tgate_9 dw.sys matches 0
function gallery:trap_gate_off_wire
scoreboard players set #party dw.f_read_the_label 1
scoreboard players set #party dw.f_hall_sealed 0
scoreboard players set #party dw.f_hall_sealed 0
scoreboard players set #party dw.s_labels_read 100
function gallery:trap_gate_tick
execute store success score #tgate_10 dw.sys if block 5 67 22 minecraft:air
assert score #tgate_10 dw.sys matches 0
scoreboard players set #party dw.f_read_the_label 0
function gallery:trap_gate_tick
execute store success score #tgate_11 dw.sys if block 5 67 22 minecraft:air
assert score #tgate_11 dw.sys matches 1
scoreboard players set #party dw.f_read_the_label 1
function gallery:trap_gate_tick
execute store success score #tgate_12 dw.sys if block 5 67 22 minecraft:air
assert score #tgate_12 dw.sys matches 0
scoreboard players set #party dw.f_hall_sealed 1
function gallery:trap_gate_tick
execute store success score #tgate_13 dw.sys if block 5 67 22 minecraft:air
assert score #tgate_13 dw.sys matches 1
scoreboard players set #party dw.f_hall_sealed 0
function gallery:trap_gate_tick
execute store success score #tgate_14 dw.sys if block 5 67 22 minecraft:air
assert score #tgate_14 dw.sys matches 0
scoreboard players set #party dw.f_hall_sealed 1
function gallery:trap_gate_tick
execute store success score #tgate_15 dw.sys if block 5 67 22 minecraft:air
assert score #tgate_15 dw.sys matches 1
scoreboard players set #party dw.f_hall_sealed 0
function gallery:trap_gate_tick
execute store success score #tgate_16 dw.sys if block 5 67 22 minecraft:air
assert score #tgate_16 dw.sys matches 0
scoreboard players set #party dw.s_labels_read 99
function gallery:trap_gate_tick
execute store success score #tgate_17 dw.sys if block 5 67 22 minecraft:air
assert score #tgate_17 dw.sys matches 1
scoreboard players set #party dw.s_labels_read 100
function gallery:trap_gate_tick
execute store success score #tgate_18 dw.sys if block 5 67 22 minecraft:air
assert score #tgate_18 dw.sys matches 0
