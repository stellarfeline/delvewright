execute if score #party dw.o_open_the_bay_door matches 1 run return 0
scoreboard players set #party dw.o_open_the_bay_door 1
tellraw @a {"color":"dark_gray","text":"[dw:complete gallery obj/open-the-bay-door]"}
tellraw @a {"color":"green","fallback":"Objective complete: %s","translate":"delve.gallery.delvewright.ui.objective.complete","with":[{"color":"white","fallback":"Open the bay door","translate":"delve.gallery.obj.the-reliquary.open-the-bay-door.title"}]}
execute as @a at @s run playsound minecraft:entity.experience_orb.pickup player @s
function gallery:check_q_the_reliquary
