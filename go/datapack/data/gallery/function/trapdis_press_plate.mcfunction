advancement revoke @s only gallery:trapdis_plate
execute unless score #trapdis_plate dw.sys matches 1 run tag @s add dw_acted_trapdis_plate
execute unless score #trapdis_plate dw.sys matches 1 run function gallery:trap_disarm_plate
