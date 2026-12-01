#> The Gallery: answer `trigger/dw-answer-sc-side-door-done` is heard by every player near what was pressed, not by the presser alone
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
tag @p add dw_t_ah_24
dummy dwah24 spawn
tp @a[tag=dw_t_ah_24,limit=1] 15.5 67 27.5
tp @a[name=dwah24,limit=1] 13.5 67 27.5
scoreboard players set #heard_dw_answer_sc_side_door_done dw.sys 0
execute as @a[tag=dw_t_ah_24,limit=1] run function gallery:trig_dw_answer_sc_side_door_done
assert score #heard_dw_answer_sc_side_door_done dw.sys matches 2..
dummy dwah24 leave
