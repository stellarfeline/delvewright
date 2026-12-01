execute if score #at_standard_bearer_vantage_o2_0_0_be838ec426d9fc27b dw.sys matches 0 run tp @e[tag=dw_pup_standard_bearer] 15.5 67.0 24.5 270 0
execute if score #at_standard_bearer_vantage_o2_0_0_be838ec426d9fc27b dw.sys matches 1 run tp @e[tag=dw_pup_standard_bearer] 16.03 67.0 24.5 270 0
execute if score #at_standard_bearer_vantage_o2_0_0_be838ec426d9fc27b dw.sys matches 2 run tp @e[tag=dw_pup_standard_bearer] 16.56 67.0 24.5 270 0
execute if score #at_standard_bearer_vantage_o2_0_0_be838ec426d9fc27b dw.sys matches 3 run tp @e[tag=dw_pup_standard_bearer] 17.09 67.0 24.5 270 0
execute if score #at_standard_bearer_vantage_o2_0_0_be838ec426d9fc27b dw.sys matches 4 run tp @e[tag=dw_pup_standard_bearer] 17.62 67.0 24.5 270 0
execute if score #at_standard_bearer_vantage_o2_0_0_be838ec426d9fc27b dw.sys matches 5 run tp @e[tag=dw_pup_standard_bearer] 18.15 67.0 24.5 270 0
execute if score #at_standard_bearer_vantage_o2_0_0_be838ec426d9fc27b dw.sys matches 6 run tp @e[tag=dw_pup_standard_bearer] 18.68 67.0 24.5 270 0
execute if score #at_standard_bearer_vantage_o2_0_0_be838ec426d9fc27b dw.sys matches 7 run tp @e[tag=dw_pup_standard_bearer] 19.21 67.0 24.5 309 0
execute if score #at_standard_bearer_vantage_o2_0_0_be838ec426d9fc27b dw.sys matches 8 run tp @e[tag=dw_pup_standard_bearer] 19.5 67.0 24.74 0 0
execute if score #at_standard_bearer_vantage_o2_0_0_be838ec426d9fc27b dw.sys matches 9 run tp @e[tag=dw_pup_standard_bearer] 19.5 67.0 25.26 0 0
execute if score #at_standard_bearer_vantage_o2_0_0_be838ec426d9fc27b dw.sys matches 10 run tp @e[tag=dw_pup_standard_bearer] 19.5 67.0 25.79 0 0
execute if score #at_standard_bearer_vantage_o2_0_0_be838ec426d9fc27b dw.sys matches 11 run tp @e[tag=dw_pup_standard_bearer] 19.5 67.0 26.32 0 0
execute if score #at_standard_bearer_vantage_o2_0_0_be838ec426d9fc27b dw.sys matches 12 run tp @e[tag=dw_pup_standard_bearer] 19.5 67.0 26.85 0 0
execute if score #at_standard_bearer_vantage_o2_0_0_be838ec426d9fc27b dw.sys matches 13 run tp @e[tag=dw_pup_standard_bearer] 19.5 67.0 27.38 74 0
execute if score #at_standard_bearer_vantage_o2_0_0_be838ec426d9fc27b dw.sys matches 14 run tp @e[tag=dw_pup_standard_bearer] 19.09 67.0 27.5 90 0
execute if score #at_standard_bearer_vantage_o2_0_0_be838ec426d9fc27b dw.sys matches 15 run tp @e[tag=dw_pup_standard_bearer] 18.56 67.0 27.5 90 0
execute if score #at_standard_bearer_vantage_o2_0_0_be838ec426d9fc27b dw.sys matches 16 run tp @e[tag=dw_pup_standard_bearer] 18.03 67.0 27.5 90 0
execute if score #at_standard_bearer_vantage_o2_0_0_be838ec426d9fc27b dw.sys matches 17 run tp @e[tag=dw_pup_standard_bearer] 17.5 67.0 27.5 180 0
execute if score #at_standard_bearer_vantage_o2_0_0_be838ec426d9fc27b dw.sys matches 17 run tag @e[tag=dw_pup_standard_bearer] add dw_watch
execute if score #at_standard_bearer_vantage_o2_0_0_be838ec426d9fc27b dw.sys matches 17 run function gallery:ma_arrive_standard_bearer_vantage_o2_0_0_be838ec426d9fc27b
scoreboard players add #at_standard_bearer_vantage_o2_0_0_be838ec426d9fc27b dw.sys 1
execute if score #at_standard_bearer_vantage_o2_0_0_be838ec426d9fc27b dw.sys matches 18.. run scoreboard players set #arun_standard_bearer_vantage_o2_0_0_be838ec426d9fc27b dw.sys 0
execute unless score #at_standard_bearer_vantage_o2_0_0_be838ec426d9fc27b dw.sys matches 18.. run schedule function gallery:ma_tick_standard_bearer_vantage_o2_0_0_be838ec426d9fc27b 1t
