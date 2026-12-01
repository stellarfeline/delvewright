scoreboard players add #wcen_seq dw.sys 1
scoreboard players set #wcen_n dw.sys 0
scoreboard players set #wcen_b dw.sys 0
scoreboard players set #wcen_d dw.sys 0
execute as @e[tag=dw_wave_yard_hen] run function gallery:wave_census_one_yard_hen
tellraw @a {"color":"dark_gray","extra":[{"score":{"name":"#wcen_seq","objective":"dw.sys"}},{"text":" "},{"score":{"name":"#wcen_n","objective":"dw.sys"}},{"text":" "},{"score":{"name":"#wcen_b","objective":"dw.sys"}},{"text":" "},{"score":{"name":"#wcen_d","objective":"dw.sys"}},{"text":" "},{"score":{"name":"#wcred_yard_hen","objective":"dw.sys"}},{"text":"]"}],"text":"[dw:census gallery wave/yard-hen "}
