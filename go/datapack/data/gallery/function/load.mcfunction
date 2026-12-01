gamerule max_command_sequence_length 76972942
scoreboard objectives add dw.sys dummy
execute unless score #init dw.sys matches 1 run function gallery:setup
scoreboard objectives add dw.hop dummy
scoreboard objectives add dw.hop_arc dummy
scoreboard objectives add dw.hop_y dummy
execute unless score #run_stall_6_2_0002f4de_m02639136 dw.sys matches 1 run scoreboard players set #cs_paint_stall_6_2_0002f4de_m02639136 dw.sys 1
