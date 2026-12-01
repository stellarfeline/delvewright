#> The Gallery: environment trigger `trigger/reach-the-vantage` fires its own bundle
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
tag @p add dw_t_trg_reach_the_vantage
scoreboard players set #trig_reach_the_vantage dw.sys 0
scoreboard players set #party dw.f_read_the_label 1
scoreboard players set #party dw.f_hall_sealed 0
function gallery:trig_reach_the_vantage
assert score #trig_reach_the_vantage dw.sys matches 1
