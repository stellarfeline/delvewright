execute if score #arun_standard_bearer_vantage_o2_0_0_be838ec426d9fc27b dw.sys matches 1 run return fail
tag @e[tag=dw_pup_standard_bearer] remove dw_watch
scoreboard players reset @e[tag=dw_pup_standard_bearer] dw.hop
scoreboard players set #arun_standard_bearer_vantage_o2_0_0_be838ec426d9fc27b dw.sys 1
scoreboard players set #at_standard_bearer_vantage_o2_0_0_be838ec426d9fc27b dw.sys 0
schedule function gallery:ma_tick_standard_bearer_vantage_o2_0_0_be838ec426d9fc27b 1t
