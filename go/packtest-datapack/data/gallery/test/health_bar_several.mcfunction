#> The Gallery: world init stands exactly the 4 declared health bars (spec-0073)
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
execute store result score #n_hbl dw.sys run bossbar list
assert score #n_hbl dw.sys matches 4
execute store success score #e0_hbl dw.sys run bossbar get gallery:hb_wave_muster max
assert score #e0_hbl dw.sys matches 1
execute store success score #e1_hbl dw.sys run bossbar get gallery:hb_wave_lane max
assert score #e1_hbl dw.sys matches 1
execute store success score #e2_hbl dw.sys run bossbar get gallery:hb_wave_edge max
assert score #e2_hbl dw.sys matches 1
execute store success score #e3_hbl dw.sys run bossbar get gallery:hb_actor_hall_moth max
assert score #e3_hbl dw.sys matches 1
