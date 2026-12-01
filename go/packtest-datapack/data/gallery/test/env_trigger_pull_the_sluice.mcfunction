#> The Gallery: environment trigger `trigger/pull-the-sluice` fires its own bundle, and its press answer dispatches and re-arms
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
tag @p add dw_t_trg_pull_the_sluice
scoreboard players set #trig_pull_the_sluice dw.sys 0
scoreboard players set #prs_pull_the_sluice dw.sys 0
scoreboard players set #party dw.f_hall_open 1
function gallery:trig_pull_the_sluice
assert score #trig_pull_the_sluice dw.sys matches 1
scoreboard players set #trig_pull_the_sluice dw.sys 0
scoreboard players set #party dw.f_hall_open 1
# Grant the interaction advancement, exactly as a right-click
# on the trigger's hitbox does: the record is written.
execute as @a[tag=dw_t_trg_pull_the_sluice,limit=1] run advancement grant @s only gallery:press_pull_the_sluice
execute as @a[tag=dw_t_trg_pull_the_sluice,limit=1] run function gallery:press_pull_the_sluice
assert score #trig_pull_the_sluice dw.sys matches 1
execute as @a[tag=dw_t_trg_pull_the_sluice,limit=1] if entity @s[advancements={gallery:press_pull_the_sluice=false}] run scoreboard players set #prs_pull_the_sluice dw.sys 1
assert score #prs_pull_the_sluice dw.sys matches 1
