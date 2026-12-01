scoreboard players set #cs_paint_stall_6_2_0002f4de_m02639136 dw.sys 0
execute store success score #cs_ok dw.sys run fillbiome 20 92 -8 23 99 -5 gallery:void replace gallery:music/02639136/void
execute if score #cs_ok dw.sys matches 0 run scoreboard players set #cs_paint_stall_6_2_0002f4de_m02639136 dw.sys 1
