#> The Gallery: the hop of actor `actor/hall-moth` rises 0.5 block(s) and lands where it stood
# @dummy
# @timeout 100

scoreboard players reset @s
kill @e[tag=dw_actor_hall_moth]
function gallery:spawn_actor_hall_moth
execute store result score #hopb1 dw.sys run data get entity @e[tag=dw_pup_hall_moth,limit=1] Pos[1] 1024
execute as @e[tag=dw_pup_hall_moth,limit=1] unless score @s dw.hop matches 1.. run function gallery:hop_start_2
scoreboard players set #hopt1 dw.sys 0
execute as @e[tag=dw_pup_hall_moth,limit=1] if score @s dw.hop matches 8 run scoreboard players set #hopt1 dw.sys 1
assert score #hopt1 dw.sys matches 1
function gallery:hop_tick
function gallery:hop_tick
function gallery:hop_tick
function gallery:hop_tick
execute store result score #hopy1 dw.sys run data get entity @e[tag=dw_pup_hall_moth,limit=1] Pos[1] 1024
scoreboard players operation #hopy1 dw.sys -= #hopb1 dw.sys
assert score #hopy1 dw.sys matches 512
function gallery:hop_tick
function gallery:hop_tick
function gallery:hop_tick
function gallery:hop_tick
execute store result score #hopy1 dw.sys run data get entity @e[tag=dw_pup_hall_moth,limit=1] Pos[1] 1024
scoreboard players operation #hopy1 dw.sys -= #hopb1 dw.sys
assert score #hopy1 dw.sys matches 0
scoreboard players set #hopl1 dw.sys 0
execute as @e[tag=dw_pup_hall_moth,limit=1] if score @s dw.hop matches 0 run scoreboard players set #hopl1 dw.sys 1
assert score #hopl1 dw.sys matches 1
kill @e[tag=dw_actor_hall_moth]
