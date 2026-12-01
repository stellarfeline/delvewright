#> The Gallery: answer `trigger/dw-answer-obj-press-the-case-done` is heard by every player near what was pressed, not by the presser alone
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
tag @p add dw_t_ah_2
dummy dwah2 spawn
tp @a[tag=dw_t_ah_2,limit=1] 16.5 67 9.5
tp @a[name=dwah2,limit=1] 14.5 67 9.5
scoreboard players set #heard_dw_answer_obj_press_the_case_done dw.sys 0
execute as @a[tag=dw_t_ah_2,limit=1] run function gallery:trig_dw_answer_obj_press_the_case_done
assert score #heard_dw_answer_obj_press_the_case_done dw.sys matches 2..
dummy dwah2 leave
