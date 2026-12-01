#> The Gallery: lethal volume `lethal/west-pit` withholds its wording when the blow does not land (spec-0031)
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
tag @p add dw_lethp_west_pit
tp @a[tag=dw_lethp_west_pit,limit=1] 2.5 67 3.5
scoreboard players set #leth_hp dw.sys 0
function gallery:lethal_west_pit
assert score #leth_hp dw.sys matches 1..
