advancement revoke @s only gallery:press_knock_the_bay
execute if score #party dw.qa_the_reliquary matches 1 unless score #party dw.mode matches 1 if score #party dw.o_look_in_the_east_bay matches 1 unless score #party dw.o_open_the_bay_door matches 1 run tag @s add dw_acted_trig_knock_the_bay
execute if score #party dw.qa_the_reliquary matches 1 unless score #party dw.mode matches 1 if score #party dw.o_look_in_the_east_bay matches 1 unless score #party dw.o_open_the_bay_door matches 1 run function gallery:trig_knock_the_bay
