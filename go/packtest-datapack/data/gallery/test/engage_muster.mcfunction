#> The Gallery: every hostile of `wave/muster`, once in the fight, keeps a target as far as the reach the proofs read (spec-0016 §6)
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
tag @p add dw_pt_eng_muster
kill @e[tag=dw_wave_muster]
scoreboard players set #pn_muster dw.sys 1
function gallery:spawn_muster_party
execute as @e[tag=dw_wave_muster] run damage @s 1 minecraft:player_attack by @a[tag=dw_pt_eng_muster,limit=1]
scoreboard players set #e0_muster dw.sys 0
execute as @e[tag=dw_wave_muster,type=minecraft:zombie] store result score @s dw.sys run attribute @s minecraft:follow_range get
execute as @e[tag=dw_wave_muster,type=minecraft:zombie] if score @s dw.sys matches 10.. run scoreboard players add #e0_muster dw.sys 1
scoreboard players reset @e[tag=dw_wave_muster] dw.sys
assert score #e0_muster dw.sys matches 2
scoreboard players set #e1_muster dw.sys 0
execute as @e[tag=dw_wave_muster,type=minecraft:vindicator] store result score @s dw.sys run attribute @s minecraft:follow_range get
execute as @e[tag=dw_wave_muster,type=minecraft:vindicator] if score @s dw.sys matches 12.. run scoreboard players add #e1_muster dw.sys 1
scoreboard players reset @e[tag=dw_wave_muster] dw.sys
assert score #e1_muster dw.sys matches 1
kill @e[tag=dw_wave_muster]
tag @a[tag=dw_pt_eng_muster,limit=1] remove dw_pt_eng_muster
