#> The Gallery: requires_flags gates objective `obj/take-the-bone`
# @environment gallery:solo/verb_flag_gate
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
tag @p add dw_flagtest
scoreboard players set #party dw.o_take_the_bone 0
scoreboard players set #party dw.qa_far_hall 1
scoreboard players set #party dw.mode 0
scoreboard players set #party dw.o_clear_the_muster 1
scoreboard players set #party dw.f_muster_cleared 0
scoreboard players set #party dw.f_hall_sealed 0
scoreboard players set #party dw.s_labels_read 10
give @a[tag=dw_flagtest,limit=1] minecraft:bone 1
scoreboard players set #party dw.s_labels_read 9
execute as @a[tag=dw_flagtest,limit=1] run function gallery:c_reward_take_the_bone
assert score #party dw.o_take_the_bone matches 0
scoreboard players set #party dw.f_muster_cleared 1
execute as @a[tag=dw_flagtest,limit=1] run function gallery:c_reward_take_the_bone
assert score #party dw.o_take_the_bone matches 1
