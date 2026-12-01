advancement revoke @s only gallery:press_ask_the_page
execute unless score #trig_ask_the_page dw.sys matches 1 run tag @s add dw_acted_trig_ask_the_page
execute unless score #trig_ask_the_page dw.sys matches 1 run function gallery:trig_ask_the_page
