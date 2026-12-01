#> The Gallery: environment trigger `trigger/the-hall-stands-open` fires its own bundle
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
tag @p add dw_t_trg_the_hall_stands_open
scoreboard players set #trig_the_hall_stands_open dw.sys 0
function gallery:trig_the_hall_stands_open
assert score #trig_the_hall_stands_open dw.sys matches 1
