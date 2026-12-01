#> The Gallery: `actor/standard-bearer` yields its watch to each of its 1 walk(s) — the start removes `dw_watch`, the arrival tick restores it
# @dummy
# @timeout 100

scoreboard players reset @s
kill @e[tag=dw_actor_standard_bearer]
function gallery:spawn_actor_standard_bearer
scoreboard players set #arun_standard_bearer_vantage_o2_0_0_be838ec426d9fc27b dw.sys 0
function gallery:ma_standard_bearer_vantage_o2_0_0_be838ec426d9fc27b
execute store result score #wya_5_0 dw.sys if entity @e[tag=dw_pup_standard_bearer,tag=dw_watch]
scoreboard players set #at_standard_bearer_vantage_o2_0_0_be838ec426d9fc27b dw.sys 17
function gallery:ma_tick_standard_bearer_vantage_o2_0_0_be838ec426d9fc27b
execute store result score #wyp_5_0 dw.sys if entity @e[tag=dw_pup_standard_bearer,tag=dw_watch]
kill @e[tag=dw_actor_standard_bearer]
assert score #wya_5_0 dw.sys matches 0
assert score #wyp_5_0 dw.sys matches 1
