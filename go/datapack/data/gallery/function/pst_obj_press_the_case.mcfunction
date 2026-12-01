scoreboard players set #pst_obj_press_the_case dw.sys 0
execute if score #party dw.qa_near_hall matches 1 unless score #party dw.mode matches 1 if score #party dw.o_hear_the_curator matches 1 unless score #party dw.f_hall_sealed matches 1 if score #party dw.s_labels_read matches ..9 unless score #party dw.f_hall_sealed matches 1 unless score #party dw.o_press_the_case matches 1 run scoreboard players set #pst_obj_press_the_case dw.sys 1
execute if score #party dw.o_press_the_case matches 1 run scoreboard players set #pst_obj_press_the_case dw.sys 2
