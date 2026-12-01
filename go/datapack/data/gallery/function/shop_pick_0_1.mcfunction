scoreboard players reset @s dw.shop
execute unless score #party dw.f_read_the_label matches 1 run return fail
execute if score #party dw.f_skipped_the_label matches 1 run return fail
execute unless score #party dw.s_labels_read matches 1.. run return fail
execute unless score @s dw.s_tokens matches 0.. run return fail
execute unless score @s dw.s_relics matches 0.. run return fail
execute unless score @s dw.s_toll matches 0.. run return fail
execute unless score @s dw.s_keepsake matches 0.. run return fail
execute unless score #party dw.s_labels_read matches ..9 run return fail
execute unless score #party dw.f_hall_sealed matches 1 if score #party dw.s_labels_read matches ..9 run give @s minecraft:bread 2
