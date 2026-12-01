#> The Gallery: answer `trigger/dw-answer-obj-lay-the-toll-missing-item` is heard by every player near what was pressed, not by the presser alone
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
tag @p add dw_t_ah_10
dummy dwah10 spawn
tp @a[tag=dw_t_ah_10,limit=1] 520.5 66 140.5
tp @a[name=dwah10,limit=1] 518.5 66 140.5
scoreboard players set #heard_dw_answer_obj_lay_the_toll_missing_item dw.sys 0
execute as @a[tag=dw_t_ah_10,limit=1] run function gallery:trig_dw_answer_obj_lay_the_toll_missing_item
assert score #heard_dw_answer_obj_lay_the_toll_missing_item dw.sys matches 2..
dummy dwah10 leave
