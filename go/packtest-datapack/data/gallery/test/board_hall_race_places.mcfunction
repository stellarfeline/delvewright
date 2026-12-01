#> The Gallery: board `board/hall-race` gives each named body the next place, once (spec-0135 §13)
# @dummy
# @timeout 100

scoreboard players reset @s
scoreboard players reset #bp_hall_race dw.sys
scoreboard players reset dw.r.groom dw.bd.hall_race
function gallery:board_row_hall_race_groom
assert score dw.r.groom dw.bd.hall_race matches 5
function gallery:board_row_hall_race_groom
assert score dw.r.groom dw.bd.hall_race matches 5
assert score #bp_hall_race dw.sys matches 1
scoreboard players reset #bp_hall_race dw.sys
scoreboard players reset dw.r.groom dw.bd.hall_race
