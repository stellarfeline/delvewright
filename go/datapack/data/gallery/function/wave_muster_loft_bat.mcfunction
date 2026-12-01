scoreboard players add #wmus_seq dw.sys 1
scoreboard players set #wmus_n dw.sys 0
scoreboard players set #wmus_all dw.sys 0
execute as @e[tag=dw_wave_loft_bat] run scoreboard players add #wmus_all dw.sys 1
execute as @e[tag=dw_wave_loft_bat,type=minecraft:bat] run function gallery:wave_muster_one_loft_bat_0
tellraw @a {"color":"dark_gray","extra":[{"score":{"name":"#wmus_seq","objective":"dw.sys"}},{"text":" "},{"score":{"name":"#wmus_n","objective":"dw.sys"}},{"text":" "},{"score":{"name":"#wmus_all","objective":"dw.sys"}},{"text":"]"}],"text":"[dw:muster gallery wave/loft-bat "}
