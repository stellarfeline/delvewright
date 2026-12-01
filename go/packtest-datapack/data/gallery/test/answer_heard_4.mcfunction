#> The Gallery: answer `trigger/dw-answer-obj-lay-an-emerald-missing-item` is heard by every player near what was pressed, not by the presser alone
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
tag @p add dw_t_ah_4
dummy dwah4 spawn
tp @a[tag=dw_t_ah_4,limit=1] 21.5 67 9.5
tp @a[name=dwah4,limit=1] 19.5 67 9.5
scoreboard players set #heard_dw_answer_obj_lay_an_emerald_missing_item dw.sys 0
execute as @a[tag=dw_t_ah_4,limit=1] run function gallery:trig_dw_answer_obj_lay_an_emerald_missing_item
assert score #heard_dw_answer_obj_lay_an_emerald_missing_item dw.sys matches 2..
dummy dwah4 leave
