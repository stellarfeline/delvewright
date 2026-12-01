execute unless score #arun_standard_bearer_vantage_o2_0_0_be838ec426d9fc27b dw.sys matches 1 as @e[tag=dw_pup_standard_bearer,limit=1] unless score @s dw.hop matches 1.. run function gallery:hop_start_1
scoreboard players remove #cad_near_hall_oc_hear_the_curator_0_2 dw.sys 1
execute if score #cad_near_hall_oc_hear_the_curator_0_2 dw.sys matches 1.. run schedule function gallery:cad_near_hall_oc_hear_the_curator_0_2 14t
