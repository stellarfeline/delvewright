scoreboard players set #pst_obj_lay_the_toll dw.sys 0
execute if score #party dw.qa_long_hall matches 1 if score #party dw.o_fish_off_the_slip matches 1 unless score #party dw.o_lay_the_toll matches 1 run scoreboard players set #pst_obj_lay_the_toll dw.sys 1
execute if score #party dw.o_lay_the_toll matches 1 run scoreboard players set #pst_obj_lay_the_toll dw.sys 2
