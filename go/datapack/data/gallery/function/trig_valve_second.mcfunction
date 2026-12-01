scoreboard players set #trig_valve_second dw.sys 1
tellraw @a {"color":"dark_gray","text":"[dw:complete gallery trigger/valve-second]"}
execute if score #party dw.s_valve_round matches 2 run title @a actionbar {"fallback":"Wrong valve. The pipes knock and fall quiet.","translate":"delve.gallery.fx.trig.valve-second.0.narrate"}
execute if score #party dw.s_valve_round matches 2 run scoreboard players set #party dw.s_valve_round 0
execute if score #party dw.s_valve_round matches 1 run scoreboard players set #party dw.s_valve_round 2
