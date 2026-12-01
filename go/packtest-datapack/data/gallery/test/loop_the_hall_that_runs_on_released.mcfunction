#> The Gallery: loop `loop/the-hall-that-runs-on` stood down moves nothing (spec-0086)
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
scoreboard players reset #lp_sv0_the_hall_that_runs_on_r dw.sys
execute if score #party dw.s_long_hall_crossings matches -2147483648..2147483647 run scoreboard players operation #lp_sv0_the_hall_that_runs_on_r dw.sys = #party dw.s_long_hall_crossings
kill @e[tag=dw_looptest_the_hall_that_runs_on]
scoreboard players set #party dw.s_long_hall_crossings 1
scoreboard players set #party dw.s_long_hall_crossings 2
execute store result score #lp_n0_the_hall_that_runs_on dw.sys run scoreboard players get #party dw.s_long_hall_crossings
summon minecraft:zombie 517.5 65 74.5 {Tags:["dw_looptest_the_hall_that_runs_on"],NoAI:1b,Silent:1b,PersistenceRequired:1b,Invulnerable:1b}
execute store result score #lp_in_the_hall_that_runs_on dw.sys if entity @e[tag=dw_looptest_the_hall_that_runs_on,x=516,dx=2,y=65,dy=2,z=74,dz=0]
assert score #lp_in_the_hall_that_runs_on dw.sys matches 1
execute store result score #lp_x0_the_hall_that_runs_on dw.sys run data get entity @e[tag=dw_looptest_the_hall_that_runs_on,limit=1] Pos[0] 1000
execute store result score #lp_y0_the_hall_that_runs_on dw.sys run data get entity @e[tag=dw_looptest_the_hall_that_runs_on,limit=1] Pos[1] 1000
execute store result score #lp_z0_the_hall_that_runs_on dw.sys run data get entity @e[tag=dw_looptest_the_hall_that_runs_on,limit=1] Pos[2] 1000
function gallery:loop_the_hall_that_runs_on_poll
execute store result score #lp_x1_the_hall_that_runs_on dw.sys run data get entity @e[tag=dw_looptest_the_hall_that_runs_on,limit=1] Pos[0] 1000
execute store result score #lp_y1_the_hall_that_runs_on dw.sys run data get entity @e[tag=dw_looptest_the_hall_that_runs_on,limit=1] Pos[1] 1000
execute store result score #lp_z1_the_hall_that_runs_on dw.sys run data get entity @e[tag=dw_looptest_the_hall_that_runs_on,limit=1] Pos[2] 1000
scoreboard players operation #lp_x1_the_hall_that_runs_on dw.sys -= #lp_x0_the_hall_that_runs_on dw.sys
assert score #lp_x1_the_hall_that_runs_on dw.sys matches 0
scoreboard players operation #lp_y1_the_hall_that_runs_on dw.sys -= #lp_y0_the_hall_that_runs_on dw.sys
assert score #lp_y1_the_hall_that_runs_on dw.sys matches 0
scoreboard players operation #lp_z1_the_hall_that_runs_on dw.sys -= #lp_z0_the_hall_that_runs_on dw.sys
assert score #lp_z1_the_hall_that_runs_on dw.sys matches 0
execute store result score #lp_n1_the_hall_that_runs_on dw.sys run scoreboard players get #party dw.s_long_hall_crossings
scoreboard players operation #lp_n1_the_hall_that_runs_on dw.sys -= #lp_n0_the_hall_that_runs_on dw.sys
assert score #lp_n1_the_hall_that_runs_on dw.sys matches 0
kill @e[tag=dw_looptest_the_hall_that_runs_on]
scoreboard players reset #party dw.s_long_hall_crossings
execute if score #lp_sv0_the_hall_that_runs_on_r dw.sys matches -2147483648..2147483647 run scoreboard players operation #party dw.s_long_hall_crossings = #lp_sv0_the_hall_that_runs_on_r dw.sys
