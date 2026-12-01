#> The Gallery: environment trigger `trigger/knock-the-bay` fires its own bundle, and its press answer dispatches and re-arms
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
tag @p add dw_t_trg_knock_the_bay
scoreboard players set #trig_knock_the_bay dw.sys 0
scoreboard players set #prs_knock_the_bay dw.sys 0
scoreboard players set #party dw.qa_the_reliquary 1
scoreboard players set #party dw.mode 0
scoreboard players set #party dw.o_look_in_the_east_bay 1
scoreboard players set #party dw.o_open_the_bay_door 0
function gallery:trig_knock_the_bay
assert score #trig_knock_the_bay dw.sys matches 1
scoreboard players set #trig_knock_the_bay dw.sys 0
scoreboard players set #party dw.qa_the_reliquary 1
scoreboard players set #party dw.mode 0
scoreboard players set #party dw.o_look_in_the_east_bay 1
scoreboard players set #party dw.o_open_the_bay_door 0
# Grant the interaction advancement, exactly as a right-click
# on the trigger's hitbox does: the record is written.
execute as @a[tag=dw_t_trg_knock_the_bay,limit=1] run advancement grant @s only gallery:press_knock_the_bay
execute as @a[tag=dw_t_trg_knock_the_bay,limit=1] run function gallery:press_knock_the_bay
assert score #trig_knock_the_bay dw.sys matches 1
execute as @a[tag=dw_t_trg_knock_the_bay,limit=1] if entity @s[advancements={gallery:press_knock_the_bay=false}] run scoreboard players set #prs_knock_the_bay dw.sys 1
assert score #prs_knock_the_bay dw.sys matches 1
