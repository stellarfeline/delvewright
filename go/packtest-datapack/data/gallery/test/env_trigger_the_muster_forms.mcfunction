#> The Gallery: environment trigger `trigger/the-muster-forms` fires its own bundle
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
tag @p add dw_t_trg_the_muster_forms
scoreboard players set #trig_the_muster_forms dw.sys 0
function gallery:trig_the_muster_forms
assert score #trig_the_muster_forms dw.sys matches 1
