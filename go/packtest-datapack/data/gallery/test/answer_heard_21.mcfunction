#> The Gallery: answer `trigger/dw-answer-trig-knock-the-bay-not-yet` is heard by every player near what was pressed, not by the presser alone
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
tag @p add dw_t_ah_21
dummy dwah21 spawn
tp @a[tag=dw_t_ah_21,limit=1] 6.5 67 26.5
tp @a[name=dwah21,limit=1] 4.5 67 26.5
scoreboard players set #heard_dw_answer_trig_knock_the_bay_not_yet dw.sys 0
execute as @a[tag=dw_t_ah_21,limit=1] run function gallery:trig_dw_answer_trig_knock_the_bay_not_yet
assert score #heard_dw_answer_trig_knock_the_bay_not_yet dw.sys matches 2..
dummy dwah21 leave
