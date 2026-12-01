execute if score #party dw.o_look_in_the_west_bay matches 1 run return 0
scoreboard players set #party dw.o_look_in_the_west_bay 1
tellraw @a {"color":"dark_gray","text":"[dw:complete gallery obj/look-in-the-west-bay]"}
tellraw @a {"color":"green","fallback":"Objective complete: %s","translate":"delve.gallery.delvewright.ui.objective.complete","with":[{"color":"white","fallback":"Look into the other side bay","translate":"delve.gallery.obj.the-reliquary.look-in-the-west-bay.title"}]}
execute as @a at @s run playsound minecraft:entity.experience_orb.pickup player @s
give @s minecraft:trial_key 1
function gallery:check_q_the_reliquary
