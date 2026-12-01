execute if score @s dw.hop matches 8 run tp @s ~ ~0.248046875 ~
execute if score @s dw.hop matches 7 run tp @s ~ ~0.1650390625 ~
execute if score @s dw.hop matches 6 run tp @s ~ ~0.083984375 ~
execute if score @s dw.hop matches 5 run tp @s ~ ~0.0029296875 ~
execute if score @s dw.hop matches 4 run tp @s ~ ~-0.0751953125 ~
execute if score @s dw.hop matches 3 run tp @s ~ ~-0.15234375 ~
execute if score @s dw.hop matches 2 run tp @s ~ ~-0.2275390625 ~
execute if score @s dw.hop matches 1 store result entity @s Pos[1] double 0.0009765625 run scoreboard players get @s dw.hop_y
