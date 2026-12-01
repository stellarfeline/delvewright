execute if score #party dw.o_climb_the_loft matches 1 run return 0
scoreboard players set #party dw.o_climb_the_loft 1
tellraw @a {"color":"dark_gray","text":"[dw:complete gallery obj/climb-the-loft]"}
tellraw @a {"color":"green","fallback":"Objective complete: %s","translate":"delve.gallery.delvewright.ui.objective.complete","with":[{"color":"white","fallback":"Climb to the mezzanine","translate":"delve.gallery.obj.far-hall.climb-the-loft.title"}]}
execute as @a at @s run playsound minecraft:entity.experience_orb.pickup player @s
scoreboard players set #party dw.os_climb_the_loft 1
schedule clear gallery:expire_o_climb_the_loft
schedule clear gallery:limit_tick_o_climb_the_loft
bossbar remove gallery:limit_climb_the_loft
scoreboard players set #jr_climb_the_loft.1 dw.guide 1
scoreboard players add #epoch dw.guide 1
function gallery:check_q_far_hall
