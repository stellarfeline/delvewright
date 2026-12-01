scoreboard players set #pst_trig_ask_the_page dw.sys 0
execute unless score #trig_ask_the_page dw.sys matches 1 run scoreboard players set #pst_trig_ask_the_page dw.sys 1
execute if score #trig_ask_the_page dw.sys matches 1 run scoreboard players set #pst_trig_ask_the_page dw.sys 2
