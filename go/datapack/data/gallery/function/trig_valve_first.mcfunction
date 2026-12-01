scoreboard players set #trig_valve_first dw.sys 1
tellraw @a {"color":"dark_gray","text":"[dw:complete gallery trigger/valve-first]"}
execute if score #party dw.s_valve_round matches 0 run scoreboard players set #party dw.s_valve_round 1
