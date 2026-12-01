#> The Gallery: environment trigger `trigger/valve-first` fires its own bundle, and its press answer dispatches and re-arms
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
tag @p add dw_t_trg_valve_first
scoreboard players set #trig_valve_first dw.sys 0
scoreboard players set #prs_valve_first dw.sys 0
function gallery:trig_valve_first
assert score #trig_valve_first dw.sys matches 1
scoreboard players set #trig_valve_first dw.sys 0
# Grant the interaction advancement, exactly as a right-click
# on the trigger's hitbox does: the record is written.
execute as @a[tag=dw_t_trg_valve_first,limit=1] run advancement grant @s only gallery:press_valve_first
execute as @a[tag=dw_t_trg_valve_first,limit=1] run function gallery:press_valve_first
assert score #trig_valve_first dw.sys matches 1
execute as @a[tag=dw_t_trg_valve_first,limit=1] if entity @s[advancements={gallery:press_valve_first=false}] run scoreboard players set #prs_valve_first dw.sys 1
assert score #prs_valve_first dw.sys matches 1
