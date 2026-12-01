#> The Gallery: collect -> reward completes objective
# @environment gallery:solo/verb_collect
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
tag @p add dw_t_vcol
scoreboard players set #party dw.o_take_the_emeralds 0
scoreboard players set #party dw.qa_near_hall 1
scoreboard players set #party dw.mode 0
scoreboard players set #party dw.o_press_the_case 1
scoreboard players set #party dw.f_hall_sealed 0
scoreboard players set #party dw.f_hall_sealed 0
scoreboard players set #party dw.s_labels_read 9
give @a[tag=dw_t_vcol,limit=1] minecraft:emerald[custom_name={"fallback":"Hall Emerald","italic":false,"translate":"delve.gallery.obj.near-hall.take-the-emeralds.item_name"},custom_data={dw_collect:"obj/take-the-emeralds"}] 4
execute as @a[tag=dw_t_vcol,limit=1] run function gallery:c_reward_take_the_emeralds
assert score #party dw.o_take_the_emeralds matches 1
