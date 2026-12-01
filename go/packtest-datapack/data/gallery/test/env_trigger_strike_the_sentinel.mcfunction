#> The Gallery: environment trigger `trigger/strike-the-sentinel` fires its own bundle
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
tag @p add dw_t_trg_strike_the_sentinel
scoreboard players set #trig_strike_the_sentinel dw.sys 0
scoreboard players set #party dw.f_sentinel_sunk 0
function gallery:trig_strike_the_sentinel
assert score #trig_strike_the_sentinel dw.sys matches 1
