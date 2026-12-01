#> The Gallery: environment trigger `trigger/the-gull-casts-off` fires its own bundle
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
tag @p add dw_t_trg_the_gull_casts_off
scoreboard players set #trig_the_gull_casts_off dw.sys 0
function gallery:trig_the_gull_casts_off
assert score #trig_the_gull_casts_off dw.sys matches 1
