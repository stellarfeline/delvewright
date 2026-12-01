#> The Gallery: NPC `npc/groom` node `dlg/groom-root` — every gated option is displayed exactly when its own condition holds
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
tag @p add dw_t_dvis_groom_groom_root
scoreboard players set #party dw.qa_long_hall 1
scoreboard players set #party dw.o_ask_the_groom 0
scoreboard players set #party dw.o_open_the_crate 1
scoreboard players set #rfin_down_the_yard dw.sys 1
execute as @a[tag=dw_t_dvis_groom_groom_root,limit=1] run function gallery:dmask_groom_groom_root
execute as @a[tag=dw_t_dvis_groom_groom_root,limit=1] run scoreboard players operation #dm_groom_groom_root dw.sys = @s dw.dmask
scoreboard players set #dmhi_groom_groom_root dw.sys 2
scoreboard players operation #dm_groom_groom_root dw.sys %= #dmhi_groom_groom_root dw.sys
scoreboard players set #dmlo_groom_groom_root dw.sys 1
scoreboard players operation #dm_groom_groom_root dw.sys /= #dmlo_groom_groom_root dw.sys
assert score #dm_groom_groom_root dw.sys matches 1
scoreboard players set #party dw.qa_long_hall 0
execute as @a[tag=dw_t_dvis_groom_groom_root,limit=1] run function gallery:dmask_groom_groom_root
execute as @a[tag=dw_t_dvis_groom_groom_root,limit=1] run scoreboard players operation #dm_groom_groom_root dw.sys = @s dw.dmask
scoreboard players set #dmhi_groom_groom_root dw.sys 2
scoreboard players operation #dm_groom_groom_root dw.sys %= #dmhi_groom_groom_root dw.sys
scoreboard players set #dmlo_groom_groom_root dw.sys 1
scoreboard players operation #dm_groom_groom_root dw.sys /= #dmlo_groom_groom_root dw.sys
assert score #dm_groom_groom_root dw.sys matches 0
scoreboard players set #party dw.qa_long_hall 1
scoreboard players set #party dw.o_ask_the_groom 1
execute as @a[tag=dw_t_dvis_groom_groom_root,limit=1] run function gallery:dmask_groom_groom_root
execute as @a[tag=dw_t_dvis_groom_groom_root,limit=1] run scoreboard players operation #dm_groom_groom_root dw.sys = @s dw.dmask
scoreboard players set #dmhi_groom_groom_root dw.sys 2
scoreboard players operation #dm_groom_groom_root dw.sys %= #dmhi_groom_groom_root dw.sys
scoreboard players set #dmlo_groom_groom_root dw.sys 1
scoreboard players operation #dm_groom_groom_root dw.sys /= #dmlo_groom_groom_root dw.sys
assert score #dm_groom_groom_root dw.sys matches 0
scoreboard players set #party dw.o_ask_the_groom 0
scoreboard players set #party dw.o_open_the_crate 0
execute as @a[tag=dw_t_dvis_groom_groom_root,limit=1] run function gallery:dmask_groom_groom_root
execute as @a[tag=dw_t_dvis_groom_groom_root,limit=1] run scoreboard players operation #dm_groom_groom_root dw.sys = @s dw.dmask
scoreboard players set #dmhi_groom_groom_root dw.sys 2
scoreboard players operation #dm_groom_groom_root dw.sys %= #dmhi_groom_groom_root dw.sys
scoreboard players set #dmlo_groom_groom_root dw.sys 1
scoreboard players operation #dm_groom_groom_root dw.sys /= #dmlo_groom_groom_root dw.sys
assert score #dm_groom_groom_root dw.sys matches 0
scoreboard players set #party dw.o_open_the_crate 1
scoreboard players set #rfin_down_the_yard dw.sys 0
execute as @a[tag=dw_t_dvis_groom_groom_root,limit=1] run function gallery:dmask_groom_groom_root
execute as @a[tag=dw_t_dvis_groom_groom_root,limit=1] run scoreboard players operation #dm_groom_groom_root dw.sys = @s dw.dmask
scoreboard players set #dmhi_groom_groom_root dw.sys 2
scoreboard players operation #dm_groom_groom_root dw.sys %= #dmhi_groom_groom_root dw.sys
scoreboard players set #dmlo_groom_groom_root dw.sys 1
scoreboard players operation #dm_groom_groom_root dw.sys /= #dmlo_groom_groom_root dw.sys
assert score #dm_groom_groom_root dw.sys matches 0
scoreboard players set #rfin_down_the_yard dw.sys 1
