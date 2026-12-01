scoreboard players add #party dw.xc 1
scoreboard players set #xto dw.sys 2
scoreboard players set #xcp dw.sys -1
execute if score #cp dw.sys matches 0.. run scoreboard players operation #xcp dw.sys = #cp dw.sys
scoreboard players reset @a dw.tpp
scoreboard players set #tpp dw.sys 0
execute as @a[scores={dw.classed=1}] unless data entity @s {Health:0.0f} unless score @s dw.rwait matches 1.. store result score @s dw.tpp run scoreboard players add #tpp dw.sys 1
tp @a[tag=!dw_cutscene,scores={dw.tpp=1}] 517.5 65.0 4.5
tp @a[tag=!dw_cutscene,scores={dw.tpp=2}] 516.5 65.0 4.5
tp @a[tag=!dw_cutscene,scores={dw.tpp=3}] 517.5 65.0 3.5
tp @a[tag=!dw_cutscene,scores={dw.tpp=4..}] 517.5 65.0 5.5
execute as @a[tag=dw_cutscene,scores={dw.tpp=1..}] if score @s dw.cs_saved matches 1 run function gallery:cross_long_hall_keep
scoreboard players operation @a[scores={dw.tpp=1..}] dw.xc = #party dw.xc
scoreboard players set @a[scores={dw.tpp=1..}] dw.xd 0
scoreboard players reset @a dw.tpp
