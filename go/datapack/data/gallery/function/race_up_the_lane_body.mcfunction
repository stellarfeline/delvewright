scoreboard players add @s dw.rc.up_the_lane 0
scoreboard players add @s dw.rn.up_the_lane 0
execute if score @s dw.rc.up_the_lane matches 1.. run return 0
execute if score @s dw.rn.up_the_lane matches 0 if entity @s[x=514,dx=0,y=64,dy=2,z=133,dz=0] run return run function gallery:race_up_the_lane_pass
