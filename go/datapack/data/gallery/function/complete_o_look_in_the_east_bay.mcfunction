execute if score #party dw.o_look_in_the_east_bay matches 1 run return 0
scoreboard players set #party dw.o_look_in_the_east_bay 1
tellraw @a {"color":"dark_gray","text":"[dw:complete gallery obj/look-in-the-east-bay]"}
tellraw @a {"color":"green","fallback":"Objective complete: %s","translate":"delve.gallery.delvewright.ui.objective.complete","with":[{"color":"white","fallback":"Look into one side bay","translate":"delve.gallery.obj.the-reliquary.look-in-the-east-bay.title"}]}
execute as @a at @s run playsound minecraft:entity.experience_orb.pickup player @s
execute unless score #party dw.f_hall_sealed matches 1 run function gallery:spawn_edge
function gallery:spawn_actor_bay_axolotl
give @s minecraft:water_bucket 1
function gallery:check_q_the_reliquary
