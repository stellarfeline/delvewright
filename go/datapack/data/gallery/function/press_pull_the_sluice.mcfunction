advancement revoke @s only gallery:press_pull_the_sluice
execute unless score #trig_pull_the_sluice dw.sys matches 1 if score #party dw.f_hall_open matches 1 run tag @s add dw_acted_trig_pull_the_sluice
execute unless score #trig_pull_the_sluice dw.sys matches 1 if score #party dw.f_hall_open matches 1 run function gallery:trig_pull_the_sluice
