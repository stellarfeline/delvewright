#> The Gallery: environment trigger `trigger/stand-in-the-second-bay` fires its own bundle
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
tag @p add dw_t_trg_stand_in_the_second_bay
scoreboard players set #trig_stand_in_the_second_bay dw.sys 0
function gallery:trig_stand_in_the_second_bay
assert score #trig_stand_in_the_second_bay dw.sys matches 1
