#> The Gallery: environment trigger `trigger/ask-the-page` fires its own bundle, and its press answer dispatches and re-arms
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
tag @p add dw_t_trg_ask_the_page
scoreboard players set #trig_ask_the_page dw.sys 0
scoreboard players set #prs_ask_the_page dw.sys 0
execute as @a[tag=dw_t_trg_ask_the_page,limit=1] run function gallery:trig_ask_the_page
assert score #trig_ask_the_page dw.sys matches 1
scoreboard players set #trig_ask_the_page dw.sys 0
# Grant the interaction advancement, exactly as a right-click
# on the trigger's hitbox does: the record is written.
execute as @a[tag=dw_t_trg_ask_the_page,limit=1] run advancement grant @s only gallery:press_ask_the_page
execute as @a[tag=dw_t_trg_ask_the_page,limit=1] run function gallery:press_ask_the_page
assert score #trig_ask_the_page dw.sys matches 1
execute as @a[tag=dw_t_trg_ask_the_page,limit=1] if entity @s[advancements={gallery:press_ask_the_page=false}] run scoreboard players set #prs_ask_the_page dw.sys 1
assert score #prs_ask_the_page dw.sys matches 1
