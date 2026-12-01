scoreboard players set @s dw.cast 0
execute if score #party dw.qa_near_hall matches 1 if score #party dw.f_hall_open matches 1 run scoreboard players set @s dw.cast 1
execute if score #party dw.qa_the_reliquary matches 1 if score #party dw.f_read_the_label matches 1 run scoreboard players set @s dw.cast 2
execute if score #party dw.qa_the_reliquary matches 1 if score #party dw.f_skipped_the_label matches 1 run scoreboard players set @s dw.cast 2
execute if score #party dw.qa_long_hall matches 1 if score #party dw.f_read_the_label matches 1 unless score #party dw.f_hall_sealed matches 1 if score #party dw.s_labels_read matches 0.. run scoreboard players set @s dw.cast 3
execute if score #party dw.qa_long_hall matches 1 if score #party dw.f_skipped_the_label matches 1 run scoreboard players set @s dw.cast 4
execute if score #party dw.qa_far_hall matches 1 if score #party dw.f_read_the_label matches 1 unless score #party dw.f_hall_sealed matches 1 unless score #party dw.f_hall_sealed matches 1 if score #party dw.s_labels_read matches 0.. run scoreboard players set @s dw.cast 3
execute if score #party dw.qa_far_hall matches 1 if score #party dw.f_skipped_the_label matches 1 run scoreboard players set @s dw.cast 4
