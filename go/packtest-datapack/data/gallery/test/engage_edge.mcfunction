#> The Gallery: every hostile of `wave/edge`, once in the fight, keeps a target as far as the reach the proofs read (spec-0016 §6)
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
tag @p add dw_pt_eng_edge
kill @e[tag=dw_wave_edge]
function gallery:spawn_edge
execute as @e[tag=dw_wave_edge] run damage @s 1 minecraft:player_attack by @a[tag=dw_pt_eng_edge,limit=1]
scoreboard players set #e0_edge dw.sys 0
execute as @e[tag=dw_wave_edge,type=minecraft:skeleton] store result score @s dw.sys run attribute @s minecraft:follow_range get
execute as @e[tag=dw_wave_edge,type=minecraft:skeleton] if score @s dw.sys matches 12.. run scoreboard players add #e0_edge dw.sys 1
scoreboard players reset @e[tag=dw_wave_edge] dw.sys
assert score #e0_edge dw.sys matches 1
kill @e[tag=dw_wave_edge]
tag @a[tag=dw_pt_eng_edge,limit=1] remove dw_pt_eng_edge
