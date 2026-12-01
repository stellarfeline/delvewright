#> The Gallery: taking `obj/take-the-second-seal`'s stack off the `minecraft:item_frame` completes it (spec-0111)
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
tag @p add dw_t_htake_the_second_seal
scoreboard players set #party dw.o_take_the_second_seal 0
scoreboard players set #party dw.qa_near_hall 1
scoreboard players set #party dw.mode 0
scoreboard players set #party dw.o_take_the_emeralds 1
scoreboard players set #party dw.f_mark_struck 1
scoreboard players set #party dw.f_hall_sealed 0
give @a[tag=dw_t_htake_the_second_seal,limit=1] minecraft:paper[custom_name={"fallback":"Hall Seal","italic":false,"translate":"delve.gallery.obj.near-hall.take-the-second-seal.item_name"},custom_data={dw_collect:"obj/take-the-second-seal"}] 1
execute as @a[tag=dw_t_htake_the_second_seal,limit=1] run function gallery:c_reward_take_the_second_seal
assert score #party dw.o_take_the_second_seal matches 1
