#> The Gallery: environment trigger `trigger/glimpse-the-marshal` fires its own bundle
# @environment gallery:solo/env_trigger_glimpse_the_marshal
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
tag @p add dw_t_trg_glimpse_the_marshal
scoreboard players set #trig_glimpse_the_marshal dw.sys 0
function gallery:trig_glimpse_the_marshal
assert score #trig_glimpse_the_marshal dw.sys matches 1
