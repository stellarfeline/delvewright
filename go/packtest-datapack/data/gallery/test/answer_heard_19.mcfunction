#> The Gallery: answer `trigger/dw-answer-trig-pull-the-sluice-not-yet` is heard by every player near what was pressed, not by the presser alone
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
tag @p add dw_t_ah_19
dummy dwah19 spawn
tp @a[tag=dw_t_ah_19,limit=1] 18.5 67 1.5
tp @a[name=dwah19,limit=1] 16.5 67 1.5
scoreboard players set #heard_dw_answer_trig_pull_the_sluice_not_yet dw.sys 0
execute as @a[tag=dw_t_ah_19,limit=1] run function gallery:trig_dw_answer_trig_pull_the_sluice_not_yet
assert score #heard_dw_answer_trig_pull_the_sluice_not_yet dw.sys matches 2..
dummy dwah19 leave
