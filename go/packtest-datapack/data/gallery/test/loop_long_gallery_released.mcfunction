#> The Gallery: loop `loop/long-gallery` stood down moves nothing (spec-0086)
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
scoreboard players reset #lp_sv0_long_gallery_r dw.sys
execute if score #party dw.f_hall_open matches -2147483648..2147483647 run scoreboard players operation #lp_sv0_long_gallery_r dw.sys = #party dw.f_hall_open
scoreboard players reset #lp_sv1_long_gallery_r dw.sys
execute if score #party dw.f_hall_sealed matches -2147483648..2147483647 run scoreboard players operation #lp_sv1_long_gallery_r dw.sys = #party dw.f_hall_sealed
scoreboard players reset #lp_sv2_long_gallery_r dw.sys
execute if score #party dw.s_gallery_crossings matches -2147483648..2147483647 run scoreboard players operation #lp_sv2_long_gallery_r dw.sys = #party dw.s_gallery_crossings
kill @e[tag=dw_looptest_long_gallery]
scoreboard players set #party dw.f_hall_open 1
scoreboard players reset #party dw.f_hall_sealed
scoreboard players reset #party dw.f_hall_sealed
scoreboard players set #party dw.s_gallery_crossings 1
scoreboard players set #party dw.f_hall_sealed 1
execute store result score #lp_n0_long_gallery dw.sys run scoreboard players get #party dw.s_gallery_crossings
summon minecraft:zombie 28.5 74 14.5 {Tags:["dw_looptest_long_gallery"],NoAI:1b,Silent:1b,PersistenceRequired:1b,Invulnerable:1b}
execute store result score #lp_in_long_gallery dw.sys if entity @e[tag=dw_looptest_long_gallery,x=27,dx=2,y=74,dy=2,z=14,dz=0]
assert score #lp_in_long_gallery dw.sys matches 1
execute store result score #lp_x0_long_gallery dw.sys run data get entity @e[tag=dw_looptest_long_gallery,limit=1] Pos[0] 1000
execute store result score #lp_y0_long_gallery dw.sys run data get entity @e[tag=dw_looptest_long_gallery,limit=1] Pos[1] 1000
execute store result score #lp_z0_long_gallery dw.sys run data get entity @e[tag=dw_looptest_long_gallery,limit=1] Pos[2] 1000
function gallery:loop_long_gallery_poll
execute store result score #lp_x1_long_gallery dw.sys run data get entity @e[tag=dw_looptest_long_gallery,limit=1] Pos[0] 1000
execute store result score #lp_y1_long_gallery dw.sys run data get entity @e[tag=dw_looptest_long_gallery,limit=1] Pos[1] 1000
execute store result score #lp_z1_long_gallery dw.sys run data get entity @e[tag=dw_looptest_long_gallery,limit=1] Pos[2] 1000
scoreboard players operation #lp_x1_long_gallery dw.sys -= #lp_x0_long_gallery dw.sys
assert score #lp_x1_long_gallery dw.sys matches 0
scoreboard players operation #lp_y1_long_gallery dw.sys -= #lp_y0_long_gallery dw.sys
assert score #lp_y1_long_gallery dw.sys matches 0
scoreboard players operation #lp_z1_long_gallery dw.sys -= #lp_z0_long_gallery dw.sys
assert score #lp_z1_long_gallery dw.sys matches 0
execute store result score #lp_n1_long_gallery dw.sys run scoreboard players get #party dw.s_gallery_crossings
scoreboard players operation #lp_n1_long_gallery dw.sys -= #lp_n0_long_gallery dw.sys
assert score #lp_n1_long_gallery dw.sys matches 0
kill @e[tag=dw_looptest_long_gallery]
scoreboard players reset #party dw.f_hall_open
execute if score #lp_sv0_long_gallery_r dw.sys matches -2147483648..2147483647 run scoreboard players operation #party dw.f_hall_open = #lp_sv0_long_gallery_r dw.sys
scoreboard players reset #party dw.f_hall_sealed
execute if score #lp_sv1_long_gallery_r dw.sys matches -2147483648..2147483647 run scoreboard players operation #party dw.f_hall_sealed = #lp_sv1_long_gallery_r dw.sys
scoreboard players reset #party dw.s_gallery_crossings
execute if score #lp_sv2_long_gallery_r dw.sys matches -2147483648..2147483647 run scoreboard players operation #party dw.s_gallery_crossings = #lp_sv2_long_gallery_r dw.sys
