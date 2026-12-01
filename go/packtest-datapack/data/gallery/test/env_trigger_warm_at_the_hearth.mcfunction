#> The Gallery: environment trigger `trigger/warm-at-the-hearth` fires its own bundle
# @environment gallery:solo/env_trigger_warm_at_the_hearth
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
tag @p add dw_t_trg_warm_at_the_hearth
scoreboard players set #trig_warm_at_the_hearth dw.sys 0
function gallery:trig_warm_at_the_hearth
assert score #trig_warm_at_the_hearth dw.sys matches 1
