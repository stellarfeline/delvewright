tag @s remove dw_rcg_round_the_paddock
execute if entity @s[type=minecraft:player] run function gallery:board_place_hall_race
scoreboard players set #r1st_round_the_paddock dw.sys 1
execute unless entity @a[tag=dw_rcg_round_the_paddock] run function gallery:race_round_the_paddock_end
