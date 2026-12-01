spawnpoint @a 6 67 8
data modify storage dw:cp pos set value [6, 67, 8]
scoreboard players set #cp dw.sys 0
execute if score #wseat_muster dw.sys matches 1 run function gallery:wave_reseat_muster
execute if entity @e[tag=dw_wave_lane] run function gallery:wave_reseat_lane
execute if entity @e[tag=dw_wave_yard_hen] run function gallery:wave_reseat_yard_hen
execute unless entity @e[tag=dw_pup_hall_moth] if entity @e[tag=dw_actor_hall_moth] run function gallery:actor_restand_hall_moth
execute unless entity @e[tag=dw_pup_rafter_spider] if entity @e[tag=dw_actor_rafter_spider] run function gallery:actor_restand_rafter_spider
execute unless entity @e[tag=dw_pup_the_sleeper] if entity @e[tag=dw_actor_the_sleeper] run function gallery:actor_restand_the_sleeper
execute if score #party dw.f_hall_open matches 1 unless score #party dw.f_hall_sealed matches 1 if score #party dw.s_labels_read matches ..9 run tellraw @a {"fallback":"The hearth takes the chill off.","translate":"delve.gallery.fx.near-hall.done.1.rest.0.narrate"}
function gallery:asm_rearm_arm
