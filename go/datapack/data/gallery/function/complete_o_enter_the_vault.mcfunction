execute if score #party dw.o_enter_the_vault matches 1 run return 0
scoreboard players set #party dw.o_enter_the_vault 1
tellraw @a {"color":"dark_gray","text":"[dw:complete gallery obj/enter-the-vault]"}
tellraw @a {"color":"green","fallback":"Objective complete: %s","translate":"delve.gallery.delvewright.ui.objective.complete","with":[{"color":"white","fallback":"Reach the vault","translate":"delve.gallery.obj.long-hall.enter-the-vault.title"}]}
execute as @a at @s run playsound minecraft:entity.experience_orb.pickup player @s
function gallery:works/scatter
function gallery:works/close
function gallery:cistern/tide
function gallery:check_q_long_hall
