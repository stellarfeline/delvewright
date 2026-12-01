#> The Gallery: answer `trigger/dw-answer-tgdis-inner-door-done` is heard by every player near what was pressed, not by the presser alone
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
tag @p add dw_t_ah_26
dummy dwah26 spawn
tp @a[tag=dw_t_ah_26,limit=1] 13.5 67 27.5
tp @a[name=dwah26,limit=1] 11.5 67 27.5
scoreboard players set #heard_dw_answer_tgdis_inner_door_done dw.sys 0
execute as @a[tag=dw_t_ah_26,limit=1] run function gallery:trig_dw_answer_tgdis_inner_door_done
assert score #heard_dw_answer_tgdis_inner_door_done dw.sys matches 2..
dummy dwah26 leave
