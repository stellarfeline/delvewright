#> The Gallery: board `board/hall-race` places two players in the order they cross, once each (spec-0135 §13)
# @dummy
# @timeout 100

scoreboard players reset @s
tag @p add dw_pt_bp_hall_race
kill @e[tag=dw_pt_bp2_hall_race]
summon minecraft:marker ~ ~ ~ {Tags:["dw_pt_bp2_hall_race"]}
scoreboard players reset #bp_hall_race dw.sys
scoreboard players reset @a[tag=dw_pt_bp_hall_race,limit=1] dw.bd.hall_race
scoreboard players reset @e[tag=dw_pt_bp2_hall_race,limit=1] dw.bd.hall_race
execute as @a[tag=dw_pt_bp_hall_race,limit=1] run function gallery:board_place_hall_race
execute as @e[tag=dw_pt_bp2_hall_race,limit=1] run function gallery:board_place_hall_race
execute as @a[tag=dw_pt_bp_hall_race,limit=1] run function gallery:board_place_hall_race
assert score @a[tag=dw_pt_bp_hall_race,limit=1] dw.bd.hall_race matches 5
assert score @e[tag=dw_pt_bp2_hall_race,limit=1] dw.bd.hall_race matches 4
assert score #bp_hall_race dw.sys matches 2
scoreboard players reset #bp_hall_race dw.sys
scoreboard players reset @a[tag=dw_pt_bp_hall_race,limit=1] dw.bd.hall_race
kill @e[tag=dw_pt_bp2_hall_race]
tag @a[tag=dw_pt_bp_hall_race,limit=1] remove dw_pt_bp_hall_race
