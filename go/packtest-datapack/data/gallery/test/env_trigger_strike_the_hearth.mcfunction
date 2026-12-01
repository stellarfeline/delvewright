#> The Gallery: environment trigger `trigger/strike-the-hearth` fires its own bundle, and its press answer dispatches and re-arms
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
tag @p add dw_t_trg_strike_the_hearth
scoreboard players set #trig_strike_the_hearth dw.sys 0
scoreboard players set #prs_strike_the_hearth dw.sys 0
scoreboard players set #party dw.f_hall_sealed 0
scoreboard players set #party dw.f_muster_cleared 0
scoreboard players set #party dw.s_labels_read 0
execute as @a[tag=dw_t_trg_strike_the_hearth,limit=1] run function gallery:trig_strike_the_hearth
assert score #trig_strike_the_hearth dw.sys matches 1
scoreboard players set #trig_strike_the_hearth dw.sys 0
scoreboard players set #party dw.f_hall_sealed 0
scoreboard players set #party dw.f_muster_cleared 0
scoreboard players set #party dw.s_labels_read 0
# Grant the interaction advancement, exactly as a right-click
# on the trigger's hitbox does: the record is written.
execute as @a[tag=dw_t_trg_strike_the_hearth,limit=1] run advancement grant @s only gallery:press_strike_the_hearth
execute as @a[tag=dw_t_trg_strike_the_hearth,limit=1] run function gallery:press_strike_the_hearth
assert score #trig_strike_the_hearth dw.sys matches 1
execute as @a[tag=dw_t_trg_strike_the_hearth,limit=1] if entity @s[advancements={gallery:press_strike_the_hearth=false}] run scoreboard players set #prs_strike_the_hearth dw.sys 1
assert score #prs_strike_the_hearth dw.sys matches 1
