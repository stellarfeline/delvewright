#> The Gallery: answer `trigger/dw-answer-obj-row-the-basin-not-yet` is heard by every player near what was pressed, not by the presser alone
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
tag @p add dw_t_ah_12
dummy dwah12 spawn
tp @a[tag=dw_t_ah_12,limit=1] 522.5 65 150.5
tp @a[name=dwah12,limit=1] 520.5 65 150.5
scoreboard players set #heard_dw_answer_obj_row_the_basin_not_yet dw.sys 0
execute as @a[tag=dw_t_ah_12,limit=1] run function gallery:trig_dw_answer_obj_row_the_basin_not_yet
assert score #heard_dw_answer_obj_row_the_basin_not_yet dw.sys matches 2..
dummy dwah12 leave
