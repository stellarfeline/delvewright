scoreboard players add @s dw.rc.along_the_line 0
scoreboard players add @s dw.rn.along_the_line 0
execute if score @s dw.rc.along_the_line matches 1.. run return 0
execute if score @s dw.rn.along_the_line matches 0 if entity @s[x=514,dx=4,y=64,dy=2,z=161,dz=0] run return run function gallery:race_along_the_line_pass
