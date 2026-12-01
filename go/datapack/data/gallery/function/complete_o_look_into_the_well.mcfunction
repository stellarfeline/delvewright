execute if score #party dw.o_look_into_the_well matches 1 run return 0
scoreboard players set #party dw.o_look_into_the_well 1
tellraw @a {"color":"dark_gray","text":"[dw:complete gallery obj/look-into-the-well]"}
tellraw @a {"color":"green","fallback":"Objective complete: %s","translate":"delve.gallery.delvewright.ui.objective.complete","with":[{"color":"white","fallback":"Go to the mouth of the well","translate":"delve.gallery.obj.the-reliquary.look-into-the-well.title"}]}
execute as @a at @s run playsound minecraft:entity.experience_orb.pickup player @s
function gallery:check_q_the_reliquary
