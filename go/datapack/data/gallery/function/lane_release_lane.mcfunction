data merge entity @s {Patrolling:0b}
attribute @s minecraft:follow_range base reset
execute store result score #lane_fr dw.sys run attribute @s minecraft:follow_range base get
execute if score #lane_fr dw.sys matches ..7 run attribute @s minecraft:follow_range base set 8
