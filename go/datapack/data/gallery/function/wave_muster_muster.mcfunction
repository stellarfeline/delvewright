scoreboard players add #wmus_seq dw.sys 1
scoreboard players set #wmus_n dw.sys 0
scoreboard players set #wmus_all dw.sys 0
execute as @e[tag=dw_wave_muster] run scoreboard players add #wmus_all dw.sys 1
execute as @e[tag=dw_wave_muster,type=minecraft:zombie] run function gallery:wave_muster_one_muster_0
execute as @e[tag=dw_wave_muster,type=minecraft:vindicator] run function gallery:wave_muster_one_muster_1
tellraw @a {"color":"dark_gray","extra":[{"score":{"name":"#wmus_seq","objective":"dw.sys"}},{"text":" "},{"score":{"name":"#wmus_n","objective":"dw.sys"}},{"text":" "},{"score":{"name":"#wmus_all","objective":"dw.sys"}},{"text":"]"}],"text":"[dw:muster gallery wave/muster "}
