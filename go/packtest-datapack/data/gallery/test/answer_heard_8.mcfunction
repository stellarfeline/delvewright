#> The Gallery: answer `trigger/dw-answer-obj-lift-the-lid-done` is heard by every player near what was pressed, not by the presser alone
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
tag @p add dw_t_ah_8
dummy dwah8 spawn
tp @a[tag=dw_t_ah_8,limit=1] 30.5 67 22.5
tp @a[name=dwah8,limit=1] 28.5 67 22.5
scoreboard players set #heard_dw_answer_obj_lift_the_lid_done dw.sys 0
execute as @a[tag=dw_t_ah_8,limit=1] run function gallery:trig_dw_answer_obj_lift_the_lid_done
assert score #heard_dw_answer_obj_lift_the_lid_done dw.sys matches 2..
dummy dwah8 leave
