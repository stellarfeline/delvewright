execute if score #party dw.o_open_the_crate matches 1 run return 0
scoreboard players set #party dw.o_open_the_crate 1
tellraw @a {"color":"dark_gray","text":"[dw:complete gallery obj/open-the-crate]"}
tellraw @a {"color":"green","fallback":"Objective complete: %s","translate":"delve.gallery.delvewright.ui.objective.complete","with":[{"color":"white","fallback":"Take the catch from the floating crate","translate":"delve.gallery.obj.long-hall.open-the-crate.title"}]}
execute as @a at @s run playsound minecraft:entity.experience_orb.pickup player @s
function gallery:race_down_the_yard_start
function gallery:check_q_long_hall
