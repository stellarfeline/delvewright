#> The Gallery: environment trigger `trigger/survey-the-hall` fires its own bundle, and its press answer dispatches and re-arms
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
tag @p add dw_t_trg_survey_the_hall
scoreboard players set #trig_survey_the_hall dw.sys 0
scoreboard players set #prs_survey_the_hall dw.sys 0
execute as @a[tag=dw_t_trg_survey_the_hall,limit=1] run function gallery:trig_survey_the_hall
assert score #trig_survey_the_hall dw.sys matches 1
scoreboard players set #trig_survey_the_hall dw.sys 0
# Grant the interaction advancement, exactly as a right-click
# on the trigger's hitbox does: the record is written.
execute as @a[tag=dw_t_trg_survey_the_hall,limit=1] run advancement grant @s only gallery:press_survey_the_hall
execute as @a[tag=dw_t_trg_survey_the_hall,limit=1] run function gallery:press_survey_the_hall
assert score #trig_survey_the_hall dw.sys matches 1
execute as @a[tag=dw_t_trg_survey_the_hall,limit=1] if entity @s[advancements={gallery:press_survey_the_hall=false}] run scoreboard players set #prs_survey_the_hall dw.sys 1
assert score #prs_survey_the_hall dw.sys matches 1
