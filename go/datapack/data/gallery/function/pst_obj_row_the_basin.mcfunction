scoreboard players set #pst_obj_row_the_basin dw.sys 0
execute if score #party dw.qa_long_hall matches 1 if score #party dw.o_lay_the_toll matches 1 if score #rfin_down_the_basin dw.sys matches 1 unless score #party dw.o_row_the_basin matches 1 run scoreboard players set #pst_obj_row_the_basin dw.sys 1
execute if score #party dw.o_row_the_basin matches 1 run scoreboard players set #pst_obj_row_the_basin dw.sys 2
