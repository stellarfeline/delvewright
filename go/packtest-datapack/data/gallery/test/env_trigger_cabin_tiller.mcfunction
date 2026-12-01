#> The Gallery: environment trigger `trigger/cabin-tiller` fires its own bundle, and its press answer dispatches and re-arms
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
tag @p add dw_t_trg_cabin_tiller
scoreboard players set #trig_cabin_tiller dw.sys 0
scoreboard players set #prs_cabin_tiller dw.sys 0
scoreboard players set #party dw.f_boarded 1
function gallery:trig_cabin_tiller
assert score #trig_cabin_tiller dw.sys matches 1
scoreboard players set #trig_cabin_tiller dw.sys 0
scoreboard players set #party dw.f_boarded 1
# Grant the interaction advancement, exactly as a right-click
# on the trigger's hitbox does: the record is written.
execute as @a[tag=dw_t_trg_cabin_tiller,limit=1] run advancement grant @s only gallery:press_cabin_tiller
execute as @a[tag=dw_t_trg_cabin_tiller,limit=1] run function gallery:press_cabin_tiller
assert score #trig_cabin_tiller dw.sys matches 1
execute as @a[tag=dw_t_trg_cabin_tiller,limit=1] if entity @s[advancements={gallery:press_cabin_tiller=false}] run scoreboard players set #prs_cabin_tiller dw.sys 1
assert score #prs_cabin_tiller dw.sys matches 1
