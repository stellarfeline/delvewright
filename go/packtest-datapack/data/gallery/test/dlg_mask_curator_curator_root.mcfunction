#> The Gallery: NPC `npc/curator` node `dlg/curator-root` — every gated option is displayed exactly when its own condition holds
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
tag @p add dw_t_dvis_curator_curator_root
scoreboard players set #party dw.s_labels_read 5
scoreboard players set #party dw.s_labels_read 5
scoreboard players set #party dw.qa_near_hall 1
scoreboard players set #party dw.o_hear_the_curator 0
scoreboard players set #party dw.mode 0
scoreboard players set #party dw.f_hall_sealed 0
scoreboard players set #party dw.f_hall_sealed 0
scoreboard players set #party dw.s_labels_read 5
execute as @a[tag=dw_t_dvis_curator_curator_root,limit=1] run function gallery:dmask_curator_curator_root
execute as @a[tag=dw_t_dvis_curator_curator_root,limit=1] run scoreboard players operation #dm_curator_curator_root dw.sys = @s dw.dmask
scoreboard players set #dmhi_curator_curator_root dw.sys 2
scoreboard players operation #dm_curator_curator_root dw.sys %= #dmhi_curator_curator_root dw.sys
scoreboard players set #dmlo_curator_curator_root dw.sys 1
scoreboard players operation #dm_curator_curator_root dw.sys /= #dmlo_curator_curator_root dw.sys
assert score #dm_curator_curator_root dw.sys matches 1
scoreboard players set #party dw.s_labels_read 6
execute as @a[tag=dw_t_dvis_curator_curator_root,limit=1] run function gallery:dmask_curator_curator_root
execute as @a[tag=dw_t_dvis_curator_curator_root,limit=1] run scoreboard players operation #dm_curator_curator_root dw.sys = @s dw.dmask
scoreboard players set #dmhi_curator_curator_root dw.sys 2
scoreboard players operation #dm_curator_curator_root dw.sys %= #dmhi_curator_curator_root dw.sys
scoreboard players set #dmlo_curator_curator_root dw.sys 1
scoreboard players operation #dm_curator_curator_root dw.sys /= #dmlo_curator_curator_root dw.sys
assert score #dm_curator_curator_root dw.sys matches 0
scoreboard players set #party dw.s_labels_read 5
scoreboard players set #party dw.s_labels_read 10
execute as @a[tag=dw_t_dvis_curator_curator_root,limit=1] run function gallery:dmask_curator_curator_root
execute as @a[tag=dw_t_dvis_curator_curator_root,limit=1] run scoreboard players operation #dm_curator_curator_root dw.sys = @s dw.dmask
scoreboard players set #dmhi_curator_curator_root dw.sys 2
scoreboard players operation #dm_curator_curator_root dw.sys %= #dmhi_curator_curator_root dw.sys
scoreboard players set #dmlo_curator_curator_root dw.sys 1
scoreboard players operation #dm_curator_curator_root dw.sys /= #dmlo_curator_curator_root dw.sys
assert score #dm_curator_curator_root dw.sys matches 0
scoreboard players set #party dw.s_labels_read 5
scoreboard players set #party dw.mode 1
execute as @a[tag=dw_t_dvis_curator_curator_root,limit=1] run function gallery:dmask_curator_curator_root
execute as @a[tag=dw_t_dvis_curator_curator_root,limit=1] run scoreboard players operation #dm_curator_curator_root dw.sys = @s dw.dmask
scoreboard players set #dmhi_curator_curator_root dw.sys 2
scoreboard players operation #dm_curator_curator_root dw.sys %= #dmhi_curator_curator_root dw.sys
scoreboard players set #dmlo_curator_curator_root dw.sys 1
scoreboard players operation #dm_curator_curator_root dw.sys /= #dmlo_curator_curator_root dw.sys
assert score #dm_curator_curator_root dw.sys matches 0
scoreboard players set #party dw.mode 0
scoreboard players set #party dw.qa_near_hall 0
execute as @a[tag=dw_t_dvis_curator_curator_root,limit=1] run function gallery:dmask_curator_curator_root
execute as @a[tag=dw_t_dvis_curator_curator_root,limit=1] run scoreboard players operation #dm_curator_curator_root dw.sys = @s dw.dmask
scoreboard players set #dmhi_curator_curator_root dw.sys 2
scoreboard players operation #dm_curator_curator_root dw.sys %= #dmhi_curator_curator_root dw.sys
scoreboard players set #dmlo_curator_curator_root dw.sys 1
scoreboard players operation #dm_curator_curator_root dw.sys /= #dmlo_curator_curator_root dw.sys
assert score #dm_curator_curator_root dw.sys matches 0
scoreboard players set #party dw.qa_near_hall 1
scoreboard players set #party dw.o_hear_the_curator 1
execute as @a[tag=dw_t_dvis_curator_curator_root,limit=1] run function gallery:dmask_curator_curator_root
execute as @a[tag=dw_t_dvis_curator_curator_root,limit=1] run scoreboard players operation #dm_curator_curator_root dw.sys = @s dw.dmask
scoreboard players set #dmhi_curator_curator_root dw.sys 2
scoreboard players operation #dm_curator_curator_root dw.sys %= #dmhi_curator_curator_root dw.sys
scoreboard players set #dmlo_curator_curator_root dw.sys 1
scoreboard players operation #dm_curator_curator_root dw.sys /= #dmlo_curator_curator_root dw.sys
assert score #dm_curator_curator_root dw.sys matches 0
scoreboard players set #party dw.o_hear_the_curator 0
scoreboard players set #party dw.f_hall_sealed 1
execute as @a[tag=dw_t_dvis_curator_curator_root,limit=1] run function gallery:dmask_curator_curator_root
execute as @a[tag=dw_t_dvis_curator_curator_root,limit=1] run scoreboard players operation #dm_curator_curator_root dw.sys = @s dw.dmask
scoreboard players set #dmhi_curator_curator_root dw.sys 2
scoreboard players operation #dm_curator_curator_root dw.sys %= #dmhi_curator_curator_root dw.sys
scoreboard players set #dmlo_curator_curator_root dw.sys 1
scoreboard players operation #dm_curator_curator_root dw.sys /= #dmlo_curator_curator_root dw.sys
assert score #dm_curator_curator_root dw.sys matches 0
scoreboard players set #party dw.f_hall_sealed 0
scoreboard players set #party dw.f_hall_sealed 1
execute as @a[tag=dw_t_dvis_curator_curator_root,limit=1] run function gallery:dmask_curator_curator_root
execute as @a[tag=dw_t_dvis_curator_curator_root,limit=1] run scoreboard players operation #dm_curator_curator_root dw.sys = @s dw.dmask
scoreboard players set #dmhi_curator_curator_root dw.sys 2
scoreboard players operation #dm_curator_curator_root dw.sys %= #dmhi_curator_curator_root dw.sys
scoreboard players set #dmlo_curator_curator_root dw.sys 1
scoreboard players operation #dm_curator_curator_root dw.sys /= #dmlo_curator_curator_root dw.sys
assert score #dm_curator_curator_root dw.sys matches 0
scoreboard players set #party dw.f_hall_sealed 0
scoreboard players set #party dw.s_labels_read 10
execute as @a[tag=dw_t_dvis_curator_curator_root,limit=1] run function gallery:dmask_curator_curator_root
execute as @a[tag=dw_t_dvis_curator_curator_root,limit=1] run scoreboard players operation #dm_curator_curator_root dw.sys = @s dw.dmask
scoreboard players set #dmhi_curator_curator_root dw.sys 2
scoreboard players operation #dm_curator_curator_root dw.sys %= #dmhi_curator_curator_root dw.sys
scoreboard players set #dmlo_curator_curator_root dw.sys 1
scoreboard players operation #dm_curator_curator_root dw.sys /= #dmlo_curator_curator_root dw.sys
assert score #dm_curator_curator_root dw.sys matches 0
scoreboard players set #party dw.s_labels_read 5
scoreboard players set #party dw.qa_near_hall 1
scoreboard players set #party dw.o_hear_the_curator 0
scoreboard players set #party dw.mode 0
scoreboard players set #party dw.f_hall_sealed 0
scoreboard players set #party dw.f_hall_sealed 0
scoreboard players set #party dw.s_labels_read 9
execute as @a[tag=dw_t_dvis_curator_curator_root,limit=1] run function gallery:dmask_curator_curator_root
execute as @a[tag=dw_t_dvis_curator_curator_root,limit=1] run scoreboard players operation #dm_curator_curator_root dw.sys = @s dw.dmask
scoreboard players set #dmhi_curator_curator_root dw.sys 4
scoreboard players operation #dm_curator_curator_root dw.sys %= #dmhi_curator_curator_root dw.sys
scoreboard players set #dmlo_curator_curator_root dw.sys 2
scoreboard players operation #dm_curator_curator_root dw.sys /= #dmlo_curator_curator_root dw.sys
assert score #dm_curator_curator_root dw.sys matches 1
scoreboard players set #party dw.mode 1
execute as @a[tag=dw_t_dvis_curator_curator_root,limit=1] run function gallery:dmask_curator_curator_root
execute as @a[tag=dw_t_dvis_curator_curator_root,limit=1] run scoreboard players operation #dm_curator_curator_root dw.sys = @s dw.dmask
scoreboard players set #dmhi_curator_curator_root dw.sys 4
scoreboard players operation #dm_curator_curator_root dw.sys %= #dmhi_curator_curator_root dw.sys
scoreboard players set #dmlo_curator_curator_root dw.sys 2
scoreboard players operation #dm_curator_curator_root dw.sys /= #dmlo_curator_curator_root dw.sys
assert score #dm_curator_curator_root dw.sys matches 0
scoreboard players set #party dw.mode 0
scoreboard players set #party dw.qa_near_hall 0
execute as @a[tag=dw_t_dvis_curator_curator_root,limit=1] run function gallery:dmask_curator_curator_root
execute as @a[tag=dw_t_dvis_curator_curator_root,limit=1] run scoreboard players operation #dm_curator_curator_root dw.sys = @s dw.dmask
scoreboard players set #dmhi_curator_curator_root dw.sys 4
scoreboard players operation #dm_curator_curator_root dw.sys %= #dmhi_curator_curator_root dw.sys
scoreboard players set #dmlo_curator_curator_root dw.sys 2
scoreboard players operation #dm_curator_curator_root dw.sys /= #dmlo_curator_curator_root dw.sys
assert score #dm_curator_curator_root dw.sys matches 0
scoreboard players set #party dw.qa_near_hall 1
scoreboard players set #party dw.o_hear_the_curator 1
execute as @a[tag=dw_t_dvis_curator_curator_root,limit=1] run function gallery:dmask_curator_curator_root
execute as @a[tag=dw_t_dvis_curator_curator_root,limit=1] run scoreboard players operation #dm_curator_curator_root dw.sys = @s dw.dmask
scoreboard players set #dmhi_curator_curator_root dw.sys 4
scoreboard players operation #dm_curator_curator_root dw.sys %= #dmhi_curator_curator_root dw.sys
scoreboard players set #dmlo_curator_curator_root dw.sys 2
scoreboard players operation #dm_curator_curator_root dw.sys /= #dmlo_curator_curator_root dw.sys
assert score #dm_curator_curator_root dw.sys matches 0
scoreboard players set #party dw.o_hear_the_curator 0
scoreboard players set #party dw.f_hall_sealed 1
execute as @a[tag=dw_t_dvis_curator_curator_root,limit=1] run function gallery:dmask_curator_curator_root
execute as @a[tag=dw_t_dvis_curator_curator_root,limit=1] run scoreboard players operation #dm_curator_curator_root dw.sys = @s dw.dmask
scoreboard players set #dmhi_curator_curator_root dw.sys 4
scoreboard players operation #dm_curator_curator_root dw.sys %= #dmhi_curator_curator_root dw.sys
scoreboard players set #dmlo_curator_curator_root dw.sys 2
scoreboard players operation #dm_curator_curator_root dw.sys /= #dmlo_curator_curator_root dw.sys
assert score #dm_curator_curator_root dw.sys matches 0
scoreboard players set #party dw.f_hall_sealed 0
scoreboard players set #party dw.f_hall_sealed 1
execute as @a[tag=dw_t_dvis_curator_curator_root,limit=1] run function gallery:dmask_curator_curator_root
execute as @a[tag=dw_t_dvis_curator_curator_root,limit=1] run scoreboard players operation #dm_curator_curator_root dw.sys = @s dw.dmask
scoreboard players set #dmhi_curator_curator_root dw.sys 4
scoreboard players operation #dm_curator_curator_root dw.sys %= #dmhi_curator_curator_root dw.sys
scoreboard players set #dmlo_curator_curator_root dw.sys 2
scoreboard players operation #dm_curator_curator_root dw.sys /= #dmlo_curator_curator_root dw.sys
assert score #dm_curator_curator_root dw.sys matches 0
scoreboard players set #party dw.f_hall_sealed 0
scoreboard players set #party dw.s_labels_read 10
execute as @a[tag=dw_t_dvis_curator_curator_root,limit=1] run function gallery:dmask_curator_curator_root
execute as @a[tag=dw_t_dvis_curator_curator_root,limit=1] run scoreboard players operation #dm_curator_curator_root dw.sys = @s dw.dmask
scoreboard players set #dmhi_curator_curator_root dw.sys 4
scoreboard players operation #dm_curator_curator_root dw.sys %= #dmhi_curator_curator_root dw.sys
scoreboard players set #dmlo_curator_curator_root dw.sys 2
scoreboard players operation #dm_curator_curator_root dw.sys /= #dmlo_curator_curator_root dw.sys
assert score #dm_curator_curator_root dw.sys matches 0
scoreboard players set #party dw.s_labels_read 9
