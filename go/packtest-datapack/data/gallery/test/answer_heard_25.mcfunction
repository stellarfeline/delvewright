#> The Gallery: answer `trigger/dw-answer-bf-0-not-yet` is heard by every player near what was pressed, not by the presser alone
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
tag @p add dw_t_ah_25
dummy dwah25 spawn
tp @a[tag=dw_t_ah_25,limit=1] 6.5 67 9.5
tp @a[name=dwah25,limit=1] 4.5 67 9.5
scoreboard players set #heard_dw_answer_bf_0_not_yet dw.sys 0
execute as @a[tag=dw_t_ah_25,limit=1] run function gallery:trig_dw_answer_bf_0_not_yet
assert score #heard_dw_answer_bf_0_not_yet dw.sys matches 2..
dummy dwah25 leave
