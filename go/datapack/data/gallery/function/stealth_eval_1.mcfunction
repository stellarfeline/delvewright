scoreboard players set @s dw.st_safe 0
execute if entity @s[x=11,dx=8,y=64,dy=6,z=20,dz=8] run scoreboard players set @s dw.st_safe 1
execute if score @s dw.st_safe matches 1 run scoreboard players set @s dw.st_grace 0
execute if score @s dw.st_safe matches 0 run scoreboard players add @s dw.st_grace 1
execute if score @s dw.st_grace matches 120.. run function gallery:stealth_caught_1
