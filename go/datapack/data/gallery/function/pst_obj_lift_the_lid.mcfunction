scoreboard players set #pst_obj_lift_the_lid dw.sys 0
execute if score #party dw.qa_the_reliquary matches 1 unless score #party dw.mode matches 1 if score #party dw.o_open_the_bay_door matches 1 if score #q_lift_the_lid_0 dw.sys matches 1.. unless score #party dw.o_lift_the_lid matches 1 run scoreboard players set #pst_obj_lift_the_lid dw.sys 1
execute if score #party dw.o_lift_the_lid matches 1 run scoreboard players set #pst_obj_lift_the_lid dw.sys 2
