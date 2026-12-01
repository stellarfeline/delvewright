scoreboard players add @s dw.rc.the_march 0
scoreboard players add @s dw.rn.the_march 0
execute if score @s dw.rc.the_march matches 1.. run return 0
execute if score @s dw.rn.the_march matches 0 if entity @s[x=16,dx=2,y=66,dy=2,z=26,dz=2] run return run function gallery:race_the_march_pass
