#> The Gallery: answer `trigger/dw-answer-sc-side-door-not-yet` is heard by every player near what was pressed, not by the presser alone
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
tag @p add dw_t_ah_23
dummy dwah23 spawn
execute at @a[tag=dw_t_ah_23,limit=1] run tp @a[name=dwah23,limit=1] ~1 ~ ~
scoreboard players set #heard_dw_answer_sc_side_door_not_yet dw.sys 0
execute as @a[tag=dw_t_ah_23,limit=1] run function gallery:trig_dw_answer_sc_side_door_not_yet
assert score #heard_dw_answer_sc_side_door_not_yet dw.sys matches 2..
dummy dwah23 leave
