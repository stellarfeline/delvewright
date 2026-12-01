#> The Gallery: answer `trigger/dw-answer-trig-read-the-label-not-yet` is heard by every player near what was pressed, not by the presser alone
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
tag @p add dw_t_ah_14
dummy dwah14 spawn
tp @a[tag=dw_t_ah_14,limit=1] 15.5 67 9.5
tp @a[name=dwah14,limit=1] 13.5 67 9.5
scoreboard players set #heard_dw_answer_trig_read_the_label_not_yet dw.sys 0
execute as @a[tag=dw_t_ah_14,limit=1] run function gallery:trig_dw_answer_trig_read_the_label_not_yet
assert score #heard_dw_answer_trig_read_the_label_not_yet dw.sys matches 2..
dummy dwah14 leave
