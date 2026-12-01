#> The Gallery: environment trigger `trigger/west-bay` fires its own bundle
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
tag @p add dw_t_trg_west_bay
scoreboard players set #trig_west_bay dw.sys 0
function gallery:trig_west_bay
assert score #trig_west_bay dw.sys matches 1
