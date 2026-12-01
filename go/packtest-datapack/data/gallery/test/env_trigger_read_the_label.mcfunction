#> The Gallery: environment trigger `trigger/read-the-label` fires its own bundle, and its press answer dispatches and re-arms
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
tag @p add dw_t_trg_read_the_label
scoreboard players set #trig_read_the_label dw.sys 0
scoreboard players set #prs_read_the_label dw.sys 0
scoreboard players set #party dw.f_hall_sealed 0
scoreboard players set #party dw.f_hall_sealed 0
execute as @a[tag=dw_t_trg_read_the_label,limit=1] run function gallery:trig_read_the_label
assert score #trig_read_the_label dw.sys matches 1
scoreboard players set #trig_read_the_label dw.sys 0
scoreboard players set #party dw.f_hall_sealed 0
scoreboard players set #party dw.f_hall_sealed 0
# Grant the interaction advancement, exactly as a right-click
# on the trigger's hitbox does: the record is written.
execute as @a[tag=dw_t_trg_read_the_label,limit=1] run advancement grant @s only gallery:press_read_the_label
execute as @a[tag=dw_t_trg_read_the_label,limit=1] run function gallery:press_read_the_label
assert score #trig_read_the_label dw.sys matches 1
execute as @a[tag=dw_t_trg_read_the_label,limit=1] if entity @s[advancements={gallery:press_read_the_label=false}] run scoreboard players set #prs_read_the_label dw.sys 1
assert score #prs_read_the_label dw.sys matches 1
