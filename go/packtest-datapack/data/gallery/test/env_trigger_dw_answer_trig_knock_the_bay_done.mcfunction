#> The Gallery: environment trigger `trigger/dw-answer-trig-knock-the-bay-done` fires its own bundle, and its press answer dispatches and re-arms
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
tag @p add dw_t_trg_dw_answer_trig_knock_the_bay_done
scoreboard players set #trig_dw_answer_trig_knock_the_bay_done dw.sys 0
scoreboard players set #prs_dw_answer_trig_knock_the_bay_done dw.sys 0
execute as @a[tag=dw_t_trg_dw_answer_trig_knock_the_bay_done,limit=1] run function gallery:trig_dw_answer_trig_knock_the_bay_done
assert score #trig_dw_answer_trig_knock_the_bay_done dw.sys matches 1
scoreboard players set #trig_dw_answer_trig_knock_the_bay_done dw.sys 0
# Grant the interaction advancement, exactly as a right-click
# on the trigger's hitbox does: the record is written.
tag @a[tag=dw_t_trg_dw_answer_trig_knock_the_bay_done,limit=1] remove dw_acted_trig_knock_the_bay
scoreboard players set #trig_knock_the_bay dw.sys 0
scoreboard players set #party dw.qa_the_reliquary 1
scoreboard players set #party dw.mode 0
scoreboard players set #party dw.o_look_in_the_east_bay 1
scoreboard players set #party dw.o_open_the_bay_door 1
execute as @a[tag=dw_t_trg_dw_answer_trig_knock_the_bay_done,limit=1] run advancement grant @s only gallery:press_dw_answer_trig_knock_the_bay_done
execute as @a[tag=dw_t_trg_dw_answer_trig_knock_the_bay_done,limit=1] run function gallery:press_dw_answer_trig_knock_the_bay_done
assert score #trig_dw_answer_trig_knock_the_bay_done dw.sys matches 1
execute as @a[tag=dw_t_trg_dw_answer_trig_knock_the_bay_done,limit=1] if entity @s[advancements={gallery:press_dw_answer_trig_knock_the_bay_done=false}] run scoreboard players set #prs_dw_answer_trig_knock_the_bay_done dw.sys 1
assert score #prs_dw_answer_trig_knock_the_bay_done dw.sys matches 1
