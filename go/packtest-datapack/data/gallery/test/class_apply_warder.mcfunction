#> The Gallery: class `class/warder` applies its own kit, tag and entry warp
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
scoreboard players reset @s dw.class
scoreboard players reset @s dw.classed
tp @s 47 67 2
execute as @s run function gallery:class_apply_warder
execute store success score #cap_warder dw.sys if score @s dw.classed matches 1
assert score #cap_warder dw.sys matches 1
execute store success score #capt_warder dw.sys if entity @s[tag=dw_class_warder]
assert score #capt_warder dw.sys matches 1
execute store result score #capx_warder dw.sys run data get entity @s Pos[0] 1
assert score #capx_warder dw.sys matches 15
clear @s
tag @s remove dw_class_warder
scoreboard players reset @s dw.classed
