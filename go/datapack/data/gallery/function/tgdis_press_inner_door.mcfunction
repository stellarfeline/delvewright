advancement revoke @s only gallery:tgdis_inner_door
execute unless score #tgdis_inner_door dw.sys matches 1 run tag @s add dw_acted_tgdis_inner_door
execute unless score #tgdis_inner_door dw.sys matches 1 run function gallery:tgate_disarm_inner_door
