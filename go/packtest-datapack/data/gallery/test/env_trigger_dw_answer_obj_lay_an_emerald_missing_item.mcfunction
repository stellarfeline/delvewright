#> The Gallery: environment trigger `trigger/dw-answer-obj-lay-an-emerald-missing-item` fires its own bundle, and its press answer dispatches and re-arms
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
tag @p add dw_t_trg_dw_answer_obj_lay_an_emerald_missing_item
scoreboard players set #trig_dw_answer_obj_lay_an_emerald_missing_item dw.sys 0
scoreboard players set #prs_dw_answer_obj_lay_an_emerald_missing_item dw.sys 0
execute as @a[tag=dw_t_trg_dw_answer_obj_lay_an_emerald_missing_item,limit=1] run function gallery:trig_dw_answer_obj_lay_an_emerald_missing_item
assert score #trig_dw_answer_obj_lay_an_emerald_missing_item dw.sys matches 1
scoreboard players set #trig_dw_answer_obj_lay_an_emerald_missing_item dw.sys 0
# Grant the interaction advancement, exactly as a right-click
# on the trigger's hitbox does: the record is written.
tag @a[tag=dw_t_trg_dw_answer_obj_lay_an_emerald_missing_item,limit=1] remove dw_acted_obj_lay_an_emerald
scoreboard players set #party dw.f_hall_sealed 0
scoreboard players set #party dw.s_labels_read 9
scoreboard players set #party dw.qa_near_hall 1
scoreboard players set #party dw.mode 0
scoreboard players set #party dw.o_reach_the_counter 1
scoreboard players set #party dw.o_lay_an_emerald 0
item replace entity @a[tag=dw_t_trg_dw_answer_obj_lay_an_emerald_missing_item,limit=1] weapon.mainhand with minecraft:air
execute as @a[tag=dw_t_trg_dw_answer_obj_lay_an_emerald_missing_item,limit=1] run advancement grant @s only gallery:press_dw_answer_obj_lay_an_emerald_missing_item
execute as @a[tag=dw_t_trg_dw_answer_obj_lay_an_emerald_missing_item,limit=1] run function gallery:press_dw_answer_obj_lay_an_emerald_missing_item
assert score #trig_dw_answer_obj_lay_an_emerald_missing_item dw.sys matches 1
execute as @a[tag=dw_t_trg_dw_answer_obj_lay_an_emerald_missing_item,limit=1] if entity @s[advancements={gallery:press_dw_answer_obj_lay_an_emerald_missing_item=false}] run scoreboard players set #prs_dw_answer_obj_lay_an_emerald_missing_item dw.sys 1
assert score #prs_dw_answer_obj_lay_an_emerald_missing_item dw.sys matches 1
