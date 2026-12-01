scoreboard players set @s dw.dmask 0
execute if score #party dw.qa_far_hall matches 1 unless score #party dw.mode matches 1 if score #party dw.o_back_in_the_hall matches 1 unless score #party dw.f_hall_sealed matches 1 unless score #party dw.o_answer_the_marshal matches 1 run scoreboard players add @s dw.dmask 1
