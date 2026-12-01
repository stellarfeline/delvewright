#> The Gallery: environment trigger `trigger/skip-the-label` fires its own bundle
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
tag @p add dw_t_trg_skip_the_label
scoreboard players set #trig_skip_the_label dw.sys 0
scoreboard players set #party dw.f_hall_sealed 0
function gallery:trig_skip_the_label
assert score #trig_skip_the_label dw.sys matches 1
