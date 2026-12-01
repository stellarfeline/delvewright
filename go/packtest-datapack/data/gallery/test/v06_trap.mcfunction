#> The Gallery: trap `trap/plate` loads its dispenser payload; disarm empties it (spec-0011)
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
setblock 15 67 30 minecraft:dispenser[facing=north,triggered=false]
scoreboard players set #placed dw.sys 1
setblock 15 67 30 minecraft:dispenser
item replace block 15 67 30 container.0 with minecraft:arrow 1
execute store success score #tload_trap dw.sys if data block 15 67 30 Items[0]
assert score #tload_trap dw.sys matches 1
scoreboard players set #party dw.f_plate_disarmed 0
function gallery:trap_disarm_plate
execute store success score #tempty_trap dw.sys if data block 15 67 30 Items[0]
assert score #tempty_trap dw.sys matches 0
assert score #party dw.f_plate_disarmed matches 1
