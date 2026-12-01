scoreboard players set #pst_trig_knock_the_bay dw.sys 0
execute if score #party dw.qa_the_reliquary matches 1 unless score #party dw.mode matches 1 if score #party dw.o_look_in_the_east_bay matches 1 unless score #party dw.o_open_the_bay_door matches 1 run scoreboard players set #pst_trig_knock_the_bay dw.sys 1
execute if score #party dw.o_open_the_bay_door matches 1 run scoreboard players set #pst_trig_knock_the_bay dw.sys 2
