#> The Gallery: the sealed gate `anchor/gate-main` carries an answer the party can press
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
# Batch model: a sibling test may have driven the campaign past its
# own seal, so stage a known-OPEN gate rather than assuming one.
kill @e[tag=dw_gate_gate_main]
fill 4 67 15 5 69 15 minecraft:air replace minecraft:iron_bars
# An open gate is nothing to press: nothing armed.
execute store result score #seal_before dw.sys if entity @e[type=minecraft:interaction,tag=dw_gate_gate_main]
assert score #seal_before dw.sys matches 0
fill 4 67 15 5 69 15 minecraft:iron_bars
execute unless entity @e[tag=dw_gate_gate_main] run function gallery:seal_arm_gate_main
execute store result score #seal_armed dw.sys if entity @e[type=minecraft:interaction,tag=dw_gate_gate_main]
assert score #seal_armed dw.sys matches 1
# A re-fired seal must not stack a second, co-located set.
execute unless entity @e[tag=dw_gate_gate_main] run function gallery:seal_arm_gate_main
execute store result score #seal_again dw.sys if entity @e[type=minecraft:interaction,tag=dw_gate_gate_main]
assert score #seal_again dw.sys matches 1
# Re-opening takes the answer down with the stone (no residue).
fill 4 67 15 5 69 15 minecraft:air replace minecraft:iron_bars
kill @e[tag=dw_gate_gate_main]
execute store result score #seal_after dw.sys if entity @e[type=minecraft:interaction,tag=dw_gate_gate_main]
assert score #seal_after dw.sys matches 0
