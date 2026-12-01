execute if score #party dw.o_reach_the_hall_end matches 1 run return 0
scoreboard players set #party dw.o_reach_the_hall_end 1
tellraw @a {"color":"dark_gray","text":"[dw:complete gallery obj/reach-the-hall-end]"}
tellraw @a {"color":"green","fallback":"Objective complete: %s","translate":"delve.gallery.delvewright.ui.objective.complete","with":[{"color":"white","fallback":"Reach the light","translate":"delve.gallery.obj.long-hall.reach-the-hall-end.title"}]}
execute as @a at @s run playsound minecraft:entity.experience_orb.pickup player @s
execute if entity @e[tag=dw_actor_the_sleeper] run schedule function gallery:unseen_sweep 5t replace
execute as @e[tag=dw_actor_the_sleeper] on passengers run ride @s dismount
execute as @e[tag=dw_actor_the_sleeper] at @s run tp @s ~ -128 ~
execute as @e[tag=dw_actor_the_sleeper] run data merge entity @s {Tags:["dw_unseen"],NoGravity:1b,NoAI:1b,Silent:1b}
function gallery:spawn_yard_hen
function gallery:race_up_the_lane_start
function gallery:check_q_long_hall
