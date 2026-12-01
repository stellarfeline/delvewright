scoreboard players add @s dw.rc.down_the_basin 0
scoreboard players add @s dw.rn.down_the_basin 0
execute if score @s dw.rc.down_the_basin matches 1.. run return 0
execute if score @s dw.rn.down_the_basin matches 0 if entity @s[x=519,dx=0,y=64,dy=2,z=144,dz=0] run return run function gallery:race_down_the_basin_pass
