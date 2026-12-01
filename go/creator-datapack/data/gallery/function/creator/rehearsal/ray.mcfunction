scoreboard players add #ray dw.rh 1
execute unless block ~ ~ ~ minecraft:air unless block ~ ~ ~ minecraft:cave_air unless block ~ ~ ~ minecraft:void_air unless block ~ ~ ~ minecraft:water unless entity @e[tag=dw_rh_probe] run summon minecraft:marker ~ ~ ~ {Tags:["dw_rh_probe"]}
execute unless entity @e[tag=dw_rh_probe] if score #ray dw.rh matches ..255 positioned ^ ^ ^0.25 run function gallery:creator/rehearsal/ray
