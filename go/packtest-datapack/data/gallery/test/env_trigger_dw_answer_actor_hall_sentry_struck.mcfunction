#> The Gallery: environment trigger `trigger/dw-answer-actor-hall-sentry-struck` fires its own bundle, and its press answer dispatches and re-arms
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
tag @p add dw_t_trg_dw_answer_actor_hall_sentry_struck
scoreboard players set #trig_dw_answer_actor_hall_sentry_struck dw.sys 0
scoreboard players set #prs_dw_answer_actor_hall_sentry_struck dw.sys 0
execute as @a[tag=dw_t_trg_dw_answer_actor_hall_sentry_struck,limit=1] run function gallery:trig_dw_answer_actor_hall_sentry_struck
assert score #trig_dw_answer_actor_hall_sentry_struck dw.sys matches 1
scoreboard players set #trig_dw_answer_actor_hall_sentry_struck dw.sys 0
# Grant the interaction advancement, exactly as a right-click
# on the trigger's hitbox does: the record is written.
execute as @a[tag=dw_t_trg_dw_answer_actor_hall_sentry_struck,limit=1] run advancement grant @s only gallery:press_dw_answer_actor_hall_sentry_struck
execute as @a[tag=dw_t_trg_dw_answer_actor_hall_sentry_struck,limit=1] run function gallery:press_dw_answer_actor_hall_sentry_struck
assert score #trig_dw_answer_actor_hall_sentry_struck dw.sys matches 1
execute as @a[tag=dw_t_trg_dw_answer_actor_hall_sentry_struck,limit=1] if entity @s[advancements={gallery:press_dw_answer_actor_hall_sentry_struck=false}] run scoreboard players set #prs_dw_answer_actor_hall_sentry_struck dw.sys 1
assert score #prs_dw_answer_actor_hall_sentry_struck dw.sys matches 1
