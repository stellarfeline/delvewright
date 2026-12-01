#> The Gallery: environment trigger `trigger/dw-answer-trig-strike-the-hearth-not-yet` fires its own bundle, and its press answer dispatches and re-arms
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
tag @p add dw_t_trg_dw_answer_trig_strike_the_hearth_not_yet
scoreboard players set #trig_dw_answer_trig_strike_the_hearth_not_yet dw.sys 0
scoreboard players set #prs_dw_answer_trig_strike_the_hearth_not_yet dw.sys 0
execute as @a[tag=dw_t_trg_dw_answer_trig_strike_the_hearth_not_yet,limit=1] run function gallery:trig_dw_answer_trig_strike_the_hearth_not_yet
assert score #trig_dw_answer_trig_strike_the_hearth_not_yet dw.sys matches 1
scoreboard players set #trig_dw_answer_trig_strike_the_hearth_not_yet dw.sys 0
# Grant the interaction advancement, exactly as a right-click
# on the trigger's hitbox does: the record is written.
tag @a[tag=dw_t_trg_dw_answer_trig_strike_the_hearth_not_yet,limit=1] remove dw_acted_trig_strike_the_hearth
scoreboard players set #party dw.f_hall_sealed 0
scoreboard players set #party dw.f_muster_cleared 0
scoreboard players set #party dw.s_labels_read 0
scoreboard players set #trig_strike_the_hearth dw.sys 0
scoreboard players set #party dw.f_hall_sealed 1
execute as @a[tag=dw_t_trg_dw_answer_trig_strike_the_hearth_not_yet,limit=1] run advancement grant @s only gallery:press_dw_answer_trig_strike_the_hearth_not_yet
execute as @a[tag=dw_t_trg_dw_answer_trig_strike_the_hearth_not_yet,limit=1] run function gallery:press_dw_answer_trig_strike_the_hearth_not_yet
assert score #trig_dw_answer_trig_strike_the_hearth_not_yet dw.sys matches 1
execute as @a[tag=dw_t_trg_dw_answer_trig_strike_the_hearth_not_yet,limit=1] if entity @s[advancements={gallery:press_dw_answer_trig_strike_the_hearth_not_yet=false}] run scoreboard players set #prs_dw_answer_trig_strike_the_hearth_not_yet dw.sys 1
assert score #prs_dw_answer_trig_strike_the_hearth_not_yet dw.sys matches 1
