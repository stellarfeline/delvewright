#> The Gallery: environment trigger `trigger/step-on-the-plate` fires its own bundle, and its step dispatches as the player who stepped
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
tag @p add dw_t_trg_step_on_the_plate
scoreboard players set #trig_step_on_the_plate dw.sys 0
scoreboard players set #prs_step_on_the_plate dw.sys 0
execute as @a[tag=dw_t_trg_step_on_the_plate,limit=1] run function gallery:trig_step_on_the_plate
assert score #trig_step_on_the_plate dw.sys matches 1
scoreboard players set #trig_step_on_the_plate dw.sys 0
execute as @a[tag=dw_t_trg_step_on_the_plate,limit=1] run function gallery:step_step_on_the_plate
assert score #trig_step_on_the_plate dw.sys matches 1
execute as @a[tag=dw_t_trg_step_on_the_plate,limit=1] if entity @s[tag=dw_stp_step_on_the_plate] run scoreboard players set #prs_step_on_the_plate dw.sys 1
assert score #prs_step_on_the_plate dw.sys matches 1
tag @a[tag=dw_t_trg_step_on_the_plate,limit=1] remove dw_stp_step_on_the_plate
