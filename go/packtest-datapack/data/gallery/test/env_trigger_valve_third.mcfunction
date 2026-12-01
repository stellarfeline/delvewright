#> The Gallery: environment trigger `trigger/valve-third` fires its own bundle, and its press answer dispatches and re-arms
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
tag @p add dw_t_trg_valve_third
scoreboard players set #trig_valve_third dw.sys 0
scoreboard players set #prs_valve_third dw.sys 0
function gallery:trig_valve_third
assert score #trig_valve_third dw.sys matches 1
scoreboard players set #trig_valve_third dw.sys 0
# Grant the interaction advancement, exactly as a right-click
# on the trigger's hitbox does: the record is written.
execute as @a[tag=dw_t_trg_valve_third,limit=1] run advancement grant @s only gallery:press_valve_third
execute as @a[tag=dw_t_trg_valve_third,limit=1] run function gallery:press_valve_third
assert score #trig_valve_third dw.sys matches 1
execute as @a[tag=dw_t_trg_valve_third,limit=1] if entity @s[advancements={gallery:press_valve_third=false}] run scoreboard players set #prs_valve_third dw.sys 1
assert score #prs_valve_third dw.sys matches 1
