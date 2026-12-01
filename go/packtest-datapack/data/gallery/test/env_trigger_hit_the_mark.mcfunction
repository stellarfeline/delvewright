#> The Gallery: environment trigger `trigger/hit-the-mark` fires its own bundle, and its press answer dispatches and re-arms
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
tag @p add dw_t_trg_hit_the_mark
scoreboard players set #trig_hit_the_mark dw.sys 0
scoreboard players set #prs_hit_the_mark dw.sys 0
execute as @a[tag=dw_t_trg_hit_the_mark,limit=1] run function gallery:trig_hit_the_mark
assert score #trig_hit_the_mark dw.sys matches 1
scoreboard players set #trig_hit_the_mark dw.sys 0
# Grant the interaction advancement, exactly as a right-click
# on the trigger's hitbox does: the record is written.
execute as @a[tag=dw_t_trg_hit_the_mark,limit=1] run advancement grant @s only gallery:press_hit_the_mark
execute as @a[tag=dw_t_trg_hit_the_mark,limit=1] run function gallery:press_hit_the_mark
assert score #trig_hit_the_mark dw.sys matches 1
execute as @a[tag=dw_t_trg_hit_the_mark,limit=1] if entity @s[advancements={gallery:press_hit_the_mark=false}] run scoreboard players set #prs_hit_the_mark dw.sys 1
assert score #prs_hit_the_mark dw.sys matches 1
