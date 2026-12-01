scoreboard players set #party dw.of_climb_the_loft 1
scoreboard players set #party dw.os_climb_the_loft 1
schedule clear gallery:expire_o_climb_the_loft
schedule clear gallery:limit_tick_o_climb_the_loft
bossbar remove gallery:limit_climb_the_loft
execute if score #party dw.ann_climb_the_loft matches 1 run tellraw @a {"color":"red","fallback":"Objective failed: %s","translate":"delve.gallery.delvewright.ui.limit.failed","with":[{"color":"white","fallback":"Climb to the mezzanine","translate":"delve.gallery.obj.far-hall.climb-the-loft.title"}]}
execute if score #party dw.ann_climb_the_loft matches 1 run execute as @a at @s run playsound minecraft:block.note_block.bass player @s
function gallery:check_q_far_hall
