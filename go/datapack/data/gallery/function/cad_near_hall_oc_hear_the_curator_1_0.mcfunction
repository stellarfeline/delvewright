execute at @e[tag=dw_npc_curator,tag=dw_npc,limit=1] run particle minecraft:heart ~ ~2.25 ~ 0.3 0.2 0.3 0 3 force @a
scoreboard players remove #cad_near_hall_oc_hear_the_curator_1_0 dw.sys 1
execute if score #cad_near_hall_oc_hear_the_curator_1_0 dw.sys matches 1.. run schedule function gallery:cad_near_hall_oc_hear_the_curator_1_0 14t
