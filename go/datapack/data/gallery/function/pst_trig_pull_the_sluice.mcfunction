scoreboard players set #pst_trig_pull_the_sluice dw.sys 0
execute unless score #trig_pull_the_sluice dw.sys matches 1 if score #party dw.f_hall_open matches 1 run scoreboard players set #pst_trig_pull_the_sluice dw.sys 1
execute if score #trig_pull_the_sluice dw.sys matches 1 run scoreboard players set #pst_trig_pull_the_sluice dw.sys 2
