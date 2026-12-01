#> The Gallery: every hostile of `wave/lane`, once in the fight, keeps a target as far as the reach the proofs read (spec-0016 §6)
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
tag @p add dw_pt_eng_lane
kill @e[tag=dw_wave_lane]
function gallery:spawn_lane
execute as @e[tag=dw_wave_lane] run damage @s 1 minecraft:player_attack by @a[tag=dw_pt_eng_lane,limit=1]
function gallery:lane_tick_lane
scoreboard players set #e0_lane dw.sys 0
execute as @e[tag=dw_wave_lane,type=minecraft:vindicator] store result score @s dw.sys run attribute @s minecraft:follow_range get
execute as @e[tag=dw_wave_lane,type=minecraft:vindicator] if score @s dw.sys matches 12.. run scoreboard players add #e0_lane dw.sys 1
scoreboard players reset @e[tag=dw_wave_lane] dw.sys
assert score #e0_lane dw.sys matches 2
kill @e[tag=dw_wave_lane]
tag @a[tag=dw_pt_eng_lane,limit=1] remove dw_pt_eng_lane
