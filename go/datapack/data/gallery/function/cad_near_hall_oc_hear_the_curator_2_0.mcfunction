data merge entity @e[tag=dw_npc_curator,tag=dw_npc,limit=1] {pose:"crouching"}
data merge entity @e[tag=dw_pup_standard_bearer,limit=1] {pose:"crouching"}
scoreboard players remove #cad_near_hall_oc_hear_the_curator_2_0 dw.sys 1
execute if score #cad_near_hall_oc_hear_the_curator_2_0 dw.sys matches 1.. run schedule function gallery:cad_near_hall_oc_hear_the_curator_2_0 8t
