#> The Gallery: environment trigger `trigger/test-the-treads` fires its own bundle
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
tag @p add dw_t_trg_test_the_treads
scoreboard players set #trig_test_the_treads dw.sys 0
scoreboard players set #party dw.f_flight_relaid 1
function gallery:trig_test_the_treads
assert score #trig_test_the_treads dw.sys matches 1
