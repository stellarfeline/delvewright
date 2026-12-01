scoreboard players reset @a dw.tpp
scoreboard players set #tpp dw.sys 0
execute as @a[scores={dw.classed=1}] unless data entity @s {Health:0.0f} unless score @s dw.rwait matches 1.. store result score @s dw.tpp run scoreboard players add #tpp dw.sys 1
tp @a[tag=!dw_cutscene,scores={dw.tpp=1}] 6.5 67.0 9.5
tp @a[tag=!dw_cutscene,scores={dw.tpp=2}] 6.5 67.0 8.5
tp @a[tag=!dw_cutscene,scores={dw.tpp=3}] 6.5 67.0 10.5
tp @a[tag=!dw_cutscene,scores={dw.tpp=4..}] 5.5 67.0 8.5
execute as @a[tag=dw_cutscene,scores={dw.tpp=1..}] if score @s dw.cs_saved matches 1 run function gallery:teleport_0a958fa3aab7ae41_keep
scoreboard players reset @a dw.tpp
