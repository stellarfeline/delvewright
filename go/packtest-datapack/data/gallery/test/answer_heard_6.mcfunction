#> The Gallery: answer `trigger/dw-answer-obj-open-the-bay-door-not-yet` is heard by every player near what was pressed, not by the presser alone
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
tag @p add dw_t_ah_6
dummy dwah6 spawn
tp @a[tag=dw_t_ah_6,limit=1] 28.5 67 26.5
tp @a[name=dwah6,limit=1] 26.5 67 26.5
scoreboard players set #heard_dw_answer_obj_open_the_bay_door_not_yet dw.sys 0
execute as @a[tag=dw_t_ah_6,limit=1] run function gallery:trig_dw_answer_obj_open_the_bay_door_not_yet
assert score #heard_dw_answer_obj_open_the_bay_door_not_yet dw.sys matches 2..
dummy dwah6 leave
