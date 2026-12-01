#> The Gallery: completing `obj/reach-the-hall-end` with 3 players present seats `wave/yard-hen` once, at the count declared for 3 players
# @environment gallery:solo/party_seat_once_reach_the_hall_end
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
tag @p add dw_t_psop_reach_the_hall_end
dummy dwso1p1 spawn
tag @a[name=dwso1p1,limit=1] add dw_t_psop_reach_the_hall_end
dummy dwso1p2 spawn
tag @a[name=dwso1p2,limit=1] add dw_t_psop_reach_the_hall_end
tag @e[tag=dw_wave_yard_hen] add dw_t_pso_reach_the_hall_end
scoreboard players set #party dw.o_reach_the_hall_end 0
tag @a[tag=!dw_t_psop_reach_the_hall_end,tag=!dw_cutscene] add dw_t_psox_reach_the_hall_end
tag @a[tag=dw_t_psox_reach_the_hall_end] add dw_cutscene
execute as @a[tag=dw_t_psop_reach_the_hall_end] run function gallery:complete_o_reach_the_hall_end
tag @a[tag=dw_t_psox_reach_the_hall_end] remove dw_cutscene
tag @a[tag=dw_t_psox_reach_the_hall_end] remove dw_t_psox_reach_the_hall_end
execute store result score #pso_reach_the_hall_end_0 dw.sys if entity @e[tag=dw_wave_yard_hen,tag=!dw_t_pso_reach_the_hall_end]
assert score #pso_reach_the_hall_end_0 dw.sys matches 1
kill @e[tag=dw_wave_yard_hen,tag=!dw_t_pso_reach_the_hall_end]
tag @e[tag=dw_t_pso_reach_the_hall_end] remove dw_t_pso_reach_the_hall_end
tag @a[tag=dw_t_psop_reach_the_hall_end] remove dw_t_psop_reach_the_hall_end
dummy dwso1p1 leave
dummy dwso1p2 leave
