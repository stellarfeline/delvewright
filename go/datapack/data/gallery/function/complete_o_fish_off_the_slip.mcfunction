execute if score #party dw.o_fish_off_the_slip matches 1 run return 0
scoreboard players set #party dw.o_fish_off_the_slip 1
tellraw @a {"color":"dark_gray","text":"[dw:complete gallery obj/fish-off-the-slip]"}
tellraw @a {"color":"green","fallback":"Objective complete: %s","translate":"delve.gallery.delvewright.ui.objective.complete","with":[{"color":"white","fallback":"Get two salmon off the slip","translate":"delve.gallery.obj.long-hall.fish-off-the-slip.title"}]}
execute as @a at @s run playsound minecraft:entity.experience_orb.pickup player @s
function gallery:check_q_long_hall
