#> The Gallery: environment trigger `trigger/main-gate-answers` fires its own bundle, and its press answer dispatches and re-arms
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
tag @p add dw_t_trg_main_gate_answers
scoreboard players set #trig_main_gate_answers dw.sys 0
scoreboard players set #prs_main_gate_answers dw.sys 0
scoreboard players set #gseal_gate_main dw.sys 1
scoreboard players set #gsealed_gate_main dw.sys 1
execute as @a[tag=dw_t_trg_main_gate_answers,limit=1] run function gallery:trig_main_gate_answers
assert score #trig_main_gate_answers dw.sys matches 1
scoreboard players set #trig_main_gate_answers dw.sys 0
scoreboard players set #gseal_gate_main dw.sys 1
scoreboard players set #gsealed_gate_main dw.sys 1
# Grant the interaction advancement, exactly as a right-click
# on the trigger's hitbox does: the record is written.
execute as @a[tag=dw_t_trg_main_gate_answers,limit=1] run advancement grant @s only gallery:press_main_gate_answers
execute as @a[tag=dw_t_trg_main_gate_answers,limit=1] run function gallery:press_main_gate_answers
assert score #trig_main_gate_answers dw.sys matches 1
execute as @a[tag=dw_t_trg_main_gate_answers,limit=1] if entity @s[advancements={gallery:press_main_gate_answers=false}] run scoreboard players set #prs_main_gate_answers dw.sys 1
assert score #prs_main_gate_answers dw.sys matches 1
