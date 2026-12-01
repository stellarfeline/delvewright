execute if score #party dw.o_lift_the_lid matches 1 run return 0
scoreboard players set #party dw.o_lift_the_lid 1
tellraw @a {"color":"dark_gray","text":"[dw:complete gallery obj/lift-the-lid]"}
tellraw @a {"color":"green","fallback":"Objective complete: %s","translate":"delve.gallery.delvewright.ui.objective.complete","with":[{"color":"white","fallback":"Lift the reliquary lid","translate":"delve.gallery.obj.the-reliquary.lift-the-lid.title"}]}
execute as @a at @s run playsound minecraft:entity.experience_orb.pickup player @s
execute unless entity @e[tag=dw_i_lift_the_lid] run summon minecraft:interaction 29.5 66.99 22.5 {width:0.895f,height:0.895f,response:1b,Invulnerable:1b,Tags:["dw_fixture","dw_i_lift_the_lid","dw_trig_dw_answer_obj_lift_the_lid_not_yet","dw_trig_dw_answer_obj_lift_the_lid_done"]}
function gallery:check_q_the_reliquary
