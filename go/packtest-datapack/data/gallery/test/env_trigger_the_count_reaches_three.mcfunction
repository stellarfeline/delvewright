#> The Gallery: environment trigger `trigger/the-count-reaches-three` fires its own bundle
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
tag @p add dw_t_trg_the_count_reaches_three
scoreboard players set #trig_the_count_reaches_three dw.sys 0
function gallery:trig_the_count_reaches_three
assert score #trig_the_count_reaches_three dw.sys matches 1
