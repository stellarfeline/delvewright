execute unless score #mrun_curator_pedestal dw.sys matches 1 as @e[tag=dw_npc_curator,tag=dw_npc,limit=1] unless score @s dw.hop matches 1.. run function gallery:hop_start_1
scoreboard players remove #cad_near_hall_oc_hear_the_curator_0_0 dw.sys 1
execute if score #cad_near_hall_oc_hear_the_curator_0_0 dw.sys matches 1.. run schedule function gallery:cad_near_hall_oc_hear_the_curator_0_0 14t
