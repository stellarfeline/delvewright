execute if score #party dw.o_row_the_basin matches 1 run return 0
scoreboard players set #party dw.o_row_the_basin 1
tellraw @a {"color":"dark_gray","text":"[dw:complete gallery obj/row-the-basin]"}
tellraw @a {"color":"green","fallback":"Objective complete: %s","translate":"delve.gallery.delvewright.ui.objective.complete","with":[{"color":"white","fallback":"Throw the sluice lever","translate":"delve.gallery.obj.long-hall.row-the-basin.title"}]}
execute as @a at @s run playsound minecraft:entity.experience_orb.pickup player @s
execute unless entity @e[tag=dw_i_row_the_basin] run summon minecraft:interaction 521.8125 65.24 150.5 {width:0.395f,height:0.52f,response:1b,Invulnerable:1b,Tags:["dw_fixture","dw_i_row_the_basin","dw_trig_dw_answer_obj_row_the_basin_not_yet","dw_trig_dw_answer_obj_row_the_basin_done"]}
execute if entity @e[tag=dw_vehicle_race_pig] run schedule function gallery:unseen_sweep 5t replace
execute as @e[tag=dw_vehicle_race_pig] on passengers run ride @s dismount
execute as @e[tag=dw_vehicle_race_pig] at @s run tp @s ~ -128 ~
execute as @e[tag=dw_vehicle_race_pig] run data merge entity @s {Tags:["dw_unseen"],NoGravity:1b,NoAI:1b,Silent:1b}
schedule clear gallery:vehicle_reseat_race_pig
scoreboard objectives setdisplay sidebar
scoreboard objectives setdisplay sidebar dw.s_bounty
function gallery:spawn_actor_basin_frog
function gallery:check_q_long_hall
