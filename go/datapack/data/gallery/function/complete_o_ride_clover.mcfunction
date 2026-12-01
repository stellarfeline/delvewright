execute if score #party dw.o_ride_clover matches 1 run return 0
scoreboard players set #party dw.o_ride_clover 1
tellraw @a {"color":"dark_gray","text":"[dw:complete gallery obj/ride-clover]"}
tellraw @a {"color":"green","fallback":"Objective complete: %s","translate":"delve.gallery.delvewright.ui.objective.complete","with":[{"color":"white","fallback":"Pick up the feather","translate":"delve.gallery.obj.long-hall.ride-clover.title"}]}
execute as @a at @s run playsound minecraft:entity.experience_orb.pickup player @s
execute as @s run function gallery:board_place_hall_race
function gallery:board_row_hall_race_groom
function gallery:race_down_the_basin_start
function gallery:check_q_long_hall
