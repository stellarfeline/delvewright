#> The Gallery: NPC `npc/marshal` node `dlg/marshal-skipped` — every gated option is displayed exactly when its own condition holds
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
tag @p add dw_t_dvis_marshal_marshal_skipped
scoreboard players set #party dw.qa_far_hall 1
scoreboard players set #party dw.o_answer_the_marshal 0
scoreboard players set #party dw.mode 0
scoreboard players set #party dw.o_back_in_the_hall 1
scoreboard players set #party dw.f_hall_sealed 0
execute as @a[tag=dw_t_dvis_marshal_marshal_skipped,limit=1] run function gallery:dmask_marshal_marshal_skipped
execute as @a[tag=dw_t_dvis_marshal_marshal_skipped,limit=1] run scoreboard players operation #dm_marshal_marshal_skipped dw.sys = @s dw.dmask
scoreboard players set #dmhi_marshal_marshal_skipped dw.sys 2
scoreboard players operation #dm_marshal_marshal_skipped dw.sys %= #dmhi_marshal_marshal_skipped dw.sys
scoreboard players set #dmlo_marshal_marshal_skipped dw.sys 1
scoreboard players operation #dm_marshal_marshal_skipped dw.sys /= #dmlo_marshal_marshal_skipped dw.sys
assert score #dm_marshal_marshal_skipped dw.sys matches 1
scoreboard players set #party dw.mode 1
execute as @a[tag=dw_t_dvis_marshal_marshal_skipped,limit=1] run function gallery:dmask_marshal_marshal_skipped
execute as @a[tag=dw_t_dvis_marshal_marshal_skipped,limit=1] run scoreboard players operation #dm_marshal_marshal_skipped dw.sys = @s dw.dmask
scoreboard players set #dmhi_marshal_marshal_skipped dw.sys 2
scoreboard players operation #dm_marshal_marshal_skipped dw.sys %= #dmhi_marshal_marshal_skipped dw.sys
scoreboard players set #dmlo_marshal_marshal_skipped dw.sys 1
scoreboard players operation #dm_marshal_marshal_skipped dw.sys /= #dmlo_marshal_marshal_skipped dw.sys
assert score #dm_marshal_marshal_skipped dw.sys matches 0
scoreboard players set #party dw.mode 0
scoreboard players set #party dw.qa_far_hall 0
execute as @a[tag=dw_t_dvis_marshal_marshal_skipped,limit=1] run function gallery:dmask_marshal_marshal_skipped
execute as @a[tag=dw_t_dvis_marshal_marshal_skipped,limit=1] run scoreboard players operation #dm_marshal_marshal_skipped dw.sys = @s dw.dmask
scoreboard players set #dmhi_marshal_marshal_skipped dw.sys 2
scoreboard players operation #dm_marshal_marshal_skipped dw.sys %= #dmhi_marshal_marshal_skipped dw.sys
scoreboard players set #dmlo_marshal_marshal_skipped dw.sys 1
scoreboard players operation #dm_marshal_marshal_skipped dw.sys /= #dmlo_marshal_marshal_skipped dw.sys
assert score #dm_marshal_marshal_skipped dw.sys matches 0
scoreboard players set #party dw.qa_far_hall 1
scoreboard players set #party dw.o_answer_the_marshal 1
execute as @a[tag=dw_t_dvis_marshal_marshal_skipped,limit=1] run function gallery:dmask_marshal_marshal_skipped
execute as @a[tag=dw_t_dvis_marshal_marshal_skipped,limit=1] run scoreboard players operation #dm_marshal_marshal_skipped dw.sys = @s dw.dmask
scoreboard players set #dmhi_marshal_marshal_skipped dw.sys 2
scoreboard players operation #dm_marshal_marshal_skipped dw.sys %= #dmhi_marshal_marshal_skipped dw.sys
scoreboard players set #dmlo_marshal_marshal_skipped dw.sys 1
scoreboard players operation #dm_marshal_marshal_skipped dw.sys /= #dmlo_marshal_marshal_skipped dw.sys
assert score #dm_marshal_marshal_skipped dw.sys matches 0
scoreboard players set #party dw.o_answer_the_marshal 0
scoreboard players set #party dw.o_back_in_the_hall 0
execute as @a[tag=dw_t_dvis_marshal_marshal_skipped,limit=1] run function gallery:dmask_marshal_marshal_skipped
execute as @a[tag=dw_t_dvis_marshal_marshal_skipped,limit=1] run scoreboard players operation #dm_marshal_marshal_skipped dw.sys = @s dw.dmask
scoreboard players set #dmhi_marshal_marshal_skipped dw.sys 2
scoreboard players operation #dm_marshal_marshal_skipped dw.sys %= #dmhi_marshal_marshal_skipped dw.sys
scoreboard players set #dmlo_marshal_marshal_skipped dw.sys 1
scoreboard players operation #dm_marshal_marshal_skipped dw.sys /= #dmlo_marshal_marshal_skipped dw.sys
assert score #dm_marshal_marshal_skipped dw.sys matches 0
scoreboard players set #party dw.o_back_in_the_hall 1
scoreboard players set #party dw.f_hall_sealed 1
execute as @a[tag=dw_t_dvis_marshal_marshal_skipped,limit=1] run function gallery:dmask_marshal_marshal_skipped
execute as @a[tag=dw_t_dvis_marshal_marshal_skipped,limit=1] run scoreboard players operation #dm_marshal_marshal_skipped dw.sys = @s dw.dmask
scoreboard players set #dmhi_marshal_marshal_skipped dw.sys 2
scoreboard players operation #dm_marshal_marshal_skipped dw.sys %= #dmhi_marshal_marshal_skipped dw.sys
scoreboard players set #dmlo_marshal_marshal_skipped dw.sys 1
scoreboard players operation #dm_marshal_marshal_skipped dw.sys /= #dmlo_marshal_marshal_skipped dw.sys
assert score #dm_marshal_marshal_skipped dw.sys matches 0
scoreboard players set #party dw.f_hall_sealed 0
