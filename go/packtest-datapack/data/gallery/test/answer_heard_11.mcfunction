#> The Gallery: answer `trigger/dw-answer-obj-lay-the-toll-done` is heard by every player near what was pressed, not by the presser alone
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
tag @p add dw_t_ah_11
dummy dwah11 spawn
tp @a[tag=dw_t_ah_11,limit=1] 520.5 66 140.5
tp @a[name=dwah11,limit=1] 518.5 66 140.5
scoreboard players set #heard_dw_answer_obj_lay_the_toll_done dw.sys 0
execute as @a[tag=dw_t_ah_11,limit=1] run function gallery:trig_dw_answer_obj_lay_the_toll_done
assert score #heard_dw_answer_obj_lay_the_toll_done dw.sys matches 2..
dummy dwah11 leave
