scoreboard players add @s dw.rc.round_the_paddock 0
scoreboard players add @s dw.rn.round_the_paddock 0
execute if score @s dw.rc.round_the_paddock matches 4.. run return 0
execute if score @s dw.rn.round_the_paddock matches 0 if entity @s[x=518,dx=0,y=64,dy=2,z=134,dz=0] run return run function gallery:race_round_the_paddock_pass
execute if score @s dw.rn.round_the_paddock matches 1 if entity @s[x=517,dx=0,y=64,dy=2,z=135,dz=0] run return run function gallery:race_round_the_paddock_pass
execute if score @s dw.rn.round_the_paddock matches ..0 if entity @s[type=minecraft:player,x=517,dx=0,y=64,dy=2,z=135,dz=0] run return run title @s actionbar {"fallback":"That checkpoint is further on. Go back for the one you missed.","translate":"delve.gallery.race.round-the-paddock.missed"}
