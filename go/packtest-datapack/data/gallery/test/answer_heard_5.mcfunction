#> The Gallery: answer `trigger/dw-answer-obj-lay-an-emerald-done` is heard by every player near what was pressed, not by the presser alone
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
tag @p add dw_t_ah_5
dummy dwah5 spawn
tp @a[tag=dw_t_ah_5,limit=1] 21.5 67 9.5
tp @a[name=dwah5,limit=1] 19.5 67 9.5
scoreboard players set #heard_dw_answer_obj_lay_an_emerald_done dw.sys 0
execute as @a[tag=dw_t_ah_5,limit=1] run function gallery:trig_dw_answer_obj_lay_an_emerald_done
assert score #heard_dw_answer_obj_lay_an_emerald_done dw.sys matches 2..
dummy dwah5 leave
