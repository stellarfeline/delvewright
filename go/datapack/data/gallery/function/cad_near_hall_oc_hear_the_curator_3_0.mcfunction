execute as @e[tag=dw_npc_copyist,tag=dw_npc,limit=1] at @s run rotate @s ~20 ~
scoreboard players remove #cad_near_hall_oc_hear_the_curator_3_0 dw.sys 1
execute if score #cad_near_hall_oc_hear_the_curator_3_0 dw.sys matches 1.. run schedule function gallery:cad_near_hall_oc_hear_the_curator_3_0 1t
