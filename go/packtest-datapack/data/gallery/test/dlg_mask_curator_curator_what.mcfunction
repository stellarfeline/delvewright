#> The Gallery: NPC `npc/curator` node `dlg/curator-what` — every gated option is displayed exactly when its own condition holds
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
tag @p add dw_t_dvis_curator_curator_what
scoreboard players set #party dw.f_skipped_the_label 0
execute as @a[tag=dw_t_dvis_curator_curator_what,limit=1] run function gallery:dmask_curator_curator_what
execute as @a[tag=dw_t_dvis_curator_curator_what,limit=1] run scoreboard players operation #dm_curator_curator_what dw.sys = @s dw.dmask
scoreboard players set #dmhi_curator_curator_what dw.sys 2
scoreboard players operation #dm_curator_curator_what dw.sys %= #dmhi_curator_curator_what dw.sys
scoreboard players set #dmlo_curator_curator_what dw.sys 1
scoreboard players operation #dm_curator_curator_what dw.sys /= #dmlo_curator_curator_what dw.sys
assert score #dm_curator_curator_what dw.sys matches 1
scoreboard players set #party dw.f_skipped_the_label 1
execute as @a[tag=dw_t_dvis_curator_curator_what,limit=1] run function gallery:dmask_curator_curator_what
execute as @a[tag=dw_t_dvis_curator_curator_what,limit=1] run scoreboard players operation #dm_curator_curator_what dw.sys = @s dw.dmask
scoreboard players set #dmhi_curator_curator_what dw.sys 2
scoreboard players operation #dm_curator_curator_what dw.sys %= #dmhi_curator_curator_what dw.sys
scoreboard players set #dmlo_curator_curator_what dw.sys 1
scoreboard players operation #dm_curator_curator_what dw.sys /= #dmlo_curator_curator_what dw.sys
assert score #dm_curator_curator_what dw.sys matches 0
scoreboard players set #party dw.f_skipped_the_label 0
