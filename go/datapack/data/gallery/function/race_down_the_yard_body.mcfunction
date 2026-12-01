scoreboard players add @s dw.rc.down_the_yard 0
scoreboard players add @s dw.rn.down_the_yard 0
execute if score @s dw.rc.down_the_yard matches 1.. run return 0
execute if score @s dw.rn.down_the_yard matches 0 if entity @s[x=519,dx=0,y=64,dy=2,z=156,dz=0] run return run function gallery:race_down_the_yard_pass
