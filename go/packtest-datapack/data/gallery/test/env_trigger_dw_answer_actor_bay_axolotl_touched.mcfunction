#> The Gallery: environment trigger `trigger/dw-answer-actor-bay-axolotl-touched` fires its own bundle, and its press answer dispatches and re-arms
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
tag @p add dw_t_trg_dw_answer_actor_bay_axolotl_touched
scoreboard players set #trig_dw_answer_actor_bay_axolotl_touched dw.sys 0
scoreboard players set #prs_dw_answer_actor_bay_axolotl_touched dw.sys 0
execute as @a[tag=dw_t_trg_dw_answer_actor_bay_axolotl_touched,limit=1] run function gallery:trig_dw_answer_actor_bay_axolotl_touched
assert score #trig_dw_answer_actor_bay_axolotl_touched dw.sys matches 1
scoreboard players set #trig_dw_answer_actor_bay_axolotl_touched dw.sys 0
# Grant the interaction advancement, exactly as a right-click
# on the trigger's hitbox does: the record is written.
execute as @a[tag=dw_t_trg_dw_answer_actor_bay_axolotl_touched,limit=1] run advancement grant @s only gallery:press_dw_answer_actor_bay_axolotl_touched
execute as @a[tag=dw_t_trg_dw_answer_actor_bay_axolotl_touched,limit=1] run function gallery:press_dw_answer_actor_bay_axolotl_touched
assert score #trig_dw_answer_actor_bay_axolotl_touched dw.sys matches 1
execute as @a[tag=dw_t_trg_dw_answer_actor_bay_axolotl_touched,limit=1] if entity @s[advancements={gallery:press_dw_answer_actor_bay_axolotl_touched=false}] run scoreboard players set #prs_dw_answer_actor_bay_axolotl_touched dw.sys 1
assert score #prs_dw_answer_actor_bay_axolotl_touched dw.sys matches 1
