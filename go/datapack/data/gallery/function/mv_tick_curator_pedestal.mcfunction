execute if score #mt_curator_pedestal dw.sys matches 0 run tp @e[tag=dw_npc_curator] 10.5 67.0 5.5 326 0
execute if score #mt_curator_pedestal dw.sys matches 1 run tp @e[tag=dw_npc_curator] 10.79 67.0 5.93 326 0
execute if score #mt_curator_pedestal dw.sys matches 2 run tp @e[tag=dw_npc_curator] 11.08 67.0 6.37 326 0
execute if score #mt_curator_pedestal dw.sys matches 3 run tp @e[tag=dw_npc_curator] 11.37 67.0 6.8 326 0
execute if score #mt_curator_pedestal dw.sys matches 4 run tp @e[tag=dw_npc_curator] 11.66 67.0 7.23 326 0
execute if score #mt_curator_pedestal dw.sys matches 5 run tp @e[tag=dw_npc_curator] 11.94 67.0 7.67 326 0
execute if score #mt_curator_pedestal dw.sys matches 6 run tp @e[tag=dw_npc_curator] 12.23 67.0 8.1 324 0
execute if score #mt_curator_pedestal dw.sys matches 7 run tp @e[tag=dw_npc_curator] 12.54 67.0 8.51 288 0
execute if score #mt_curator_pedestal dw.sys matches 8 run tp @e[tag=dw_npc_curator] 13.03 67.0 8.68 288 0
execute if score #mt_curator_pedestal dw.sys matches 9 run tp @e[tag=dw_npc_curator] 13.52 67.0 8.84 288 0
execute if score #mt_curator_pedestal dw.sys matches 10 run tp @e[tag=dw_npc_curator] 14.02 67.0 9.01 288 0
execute if score #mt_curator_pedestal dw.sys matches 11 run tp @e[tag=dw_npc_curator] 14.51 67.0 9.17 288 0
execute if score #mt_curator_pedestal dw.sys matches 12 run tp @e[tag=dw_npc_curator] 15.01 67.0 9.34 288 0
execute if score #mt_curator_pedestal dw.sys matches 13 run tp @e[tag=dw_npc_curator] 15.5 67.0 9.5 180 0
execute if score #mt_curator_pedestal dw.sys matches 13 run tag @e[tag=dw_npc_curator,tag=dw_npc] add dw_watch
execute if score #mt_curator_pedestal dw.sys matches 13 run function gallery:mv_arrive_curator_pedestal
scoreboard players add #mt_curator_pedestal dw.sys 1
execute if score #mt_curator_pedestal dw.sys matches 14.. run scoreboard players set #mrun_curator_pedestal dw.sys 0
execute unless score #mt_curator_pedestal dw.sys matches 14.. run schedule function gallery:mv_tick_curator_pedestal 1t
