#> The Gallery: environment trigger `trigger/shortcut-door-barred` fires its own bundle, and its press answer dispatches and re-arms
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
tag @p add dw_t_trg_shortcut_door_barred
scoreboard players set #trig_shortcut_door_barred dw.sys 0
scoreboard players set #prs_shortcut_door_barred dw.sys 0
scoreboard players set #party dw.f_hall_open 1
scoreboard players set #party dw.f_hall_sealed 0
scoreboard players set #sc_side_door dw.sys 0
tp @a[tag=dw_t_trg_shortcut_door_barred,limit=1] 14.5 67.0 14.5
execute as @a[tag=dw_t_trg_shortcut_door_barred,limit=1] run function gallery:trig_shortcut_door_barred
assert score #trig_shortcut_door_barred dw.sys matches 1
scoreboard players set #trig_shortcut_door_barred dw.sys 0
scoreboard players set #party dw.f_hall_open 1
scoreboard players set #party dw.f_hall_sealed 0
scoreboard players set #sc_side_door dw.sys 0
tp @a[tag=dw_t_trg_shortcut_door_barred,limit=1] 14.5 67.0 14.5
# Grant the interaction advancement, exactly as a right-click
# on the trigger's hitbox does: the record is written.
execute as @a[tag=dw_t_trg_shortcut_door_barred,limit=1] run advancement grant @s only gallery:press_shortcut_door_barred
execute as @a[tag=dw_t_trg_shortcut_door_barred,limit=1] run function gallery:press_shortcut_door_barred
assert score #trig_shortcut_door_barred dw.sys matches 1
execute as @a[tag=dw_t_trg_shortcut_door_barred,limit=1] if entity @s[advancements={gallery:press_shortcut_door_barred=false}] run scoreboard players set #prs_shortcut_door_barred dw.sys 1
assert score #prs_shortcut_door_barred dw.sys matches 1
