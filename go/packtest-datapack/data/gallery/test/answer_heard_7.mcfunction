#> The Gallery: answer `trigger/dw-answer-obj-lift-the-lid-not-yet` is heard by every player near what was pressed, not by the presser alone
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
tag @p add dw_t_ah_7
dummy dwah7 spawn
tp @a[tag=dw_t_ah_7,limit=1] 30.5 67 22.5
tp @a[name=dwah7,limit=1] 28.5 67 22.5
scoreboard players set #heard_dw_answer_obj_lift_the_lid_not_yet dw.sys 0
execute as @a[tag=dw_t_ah_7,limit=1] run function gallery:trig_dw_answer_obj_lift_the_lid_not_yet
assert score #heard_dw_answer_obj_lift_the_lid_not_yet dw.sys matches 2..
dummy dwah7 leave
