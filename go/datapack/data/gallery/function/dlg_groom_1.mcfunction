scoreboard players reset @s dw.dlg_groom
scoreboard players enable @s dw.dlg_groom
execute if score #party dw.qa_long_hall matches 1 if score #party dw.o_open_the_crate matches 1 if score #rfin_down_the_yard dw.sys matches 1 unless score #party dw.o_ask_the_groom matches 1 run function gallery:complete_o_ask_the_groom
