execute if score #party dw.o_scoop_the_axolotl matches 1 run return 0
scoreboard players set #party dw.o_scoop_the_axolotl 1
tellraw @a {"color":"dark_gray","text":"[dw:complete gallery obj/scoop-the-axolotl]"}
tellraw @a {"color":"green","fallback":"Objective complete: %s","translate":"delve.gallery.delvewright.ui.objective.complete","with":[{"color":"white","fallback":"Collect the bay's axolotl in a bucket","translate":"delve.gallery.obj.the-reliquary.scoop-the-axolotl.title"}]}
execute as @a at @s run playsound minecraft:entity.experience_orb.pickup player @s
scoreboard players set #abody_aside dw.sys 0
execute if score #act_scoop_the_axolotl dw.sys matches 1 unless score #party dw.o_scoop_the_axolotl matches 1 run scoreboard players set #abody_aside dw.sys 1
execute if score #abody_aside dw.sys matches 0 at @e[tag=dw_pup_bay_axolotl,limit=1] unless entity @e[tag=dw_abody_bay_axolotl] run summon minecraft:interaction ~ ~ ~ {width:1.0f,height:2.0f,response:1b,Invulnerable:1b,Tags:["dw_borne","dw_actor_bay_axolotl","dw_abody_bay_axolotl","dw_trig_dw_answer_actor_bay_axolotl_struck","dw_trig_dw_answer_actor_bay_axolotl_touched"]}
function gallery:check_q_the_reliquary
