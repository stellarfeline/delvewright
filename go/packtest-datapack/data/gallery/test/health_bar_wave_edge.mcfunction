#> The Gallery: the health bar over wave `wave/edge` shows the fight to a player in range, follows its health, and hides when it is over (spec-0073)
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
tag @p add dw_hb2
kill @e[tag=dw_wave_muster]
scoreboard players set #wseat_muster dw.sys 0
kill @e[tag=dw_wave_edge]
tag @e[tag=dw_hb2_chip] remove dw_hb2_chip
function gallery:spawn_edge
execute at @a[tag=dw_hb2,limit=1] run tp @a[tag=dw_hb2,limit=1] ~ ~600 ~
execute at @a[tag=dw_hb2,limit=1] run tp @e[tag=dw_wave_edge,nbt=!{Health:0.0f}] ~ ~ ~
function gallery:hb_wave_edge
execute store result score #p_hb2 dw.sys run bossbar get gallery:hb_wave_edge players
assert score #p_hb2 dw.sys matches 1
execute store result score #s_hb2 dw.sys run bossbar get gallery:hb_wave_edge visible
assert score #s_hb2 dw.sys matches 1
execute store result score #v_hb2 dw.sys run bossbar get gallery:hb_wave_edge value
execute store result score #m_hb2 dw.sys run bossbar get gallery:hb_wave_edge max
assert score #m_hb2 dw.sys matches 1..
scoreboard players operation #e_hb2 dw.sys = #v_hb2 dw.sys
scoreboard players operation #e_hb2 dw.sys -= #m_hb2 dw.sys
assert score #e_hb2 dw.sys matches 0
execute as @e[tag=dw_wave_edge,nbt=!{Health:0.0f}] store result score @s dw.sys run attribute @s minecraft:max_health base get 1
scoreboard players set #x_hb2 dw.sys 0
scoreboard players operation #x_hb2 dw.sys += @e[tag=dw_wave_edge,nbt=!{Health:0.0f}] dw.sys
scoreboard players reset @e[tag=dw_wave_edge,nbt=!{Health:0.0f}] dw.sys
scoreboard players operation #x_hb2 dw.sys -= #m_hb2 dw.sys
assert score #x_hb2 dw.sys matches 0
tag @e[tag=dw_wave_edge,nbt=!{Health:0.0f},limit=1] add dw_hb2_chip
execute store result score #h_hb2 dw.sys run data get entity @e[tag=dw_hb2_chip,limit=1] Health 1
data modify entity @e[tag=dw_hb2_chip,limit=1] Health set value 1.0f
function gallery:hb_wave_edge
execute store result score #w_hb2 dw.sys run bossbar get gallery:hb_wave_edge value
scoreboard players operation #d_hb2 dw.sys = #v_hb2 dw.sys
scoreboard players operation #d_hb2 dw.sys -= #w_hb2 dw.sys
scoreboard players operation #d_hb2 dw.sys -= #h_hb2 dw.sys
scoreboard players add #d_hb2 dw.sys 1
assert score #d_hb2 dw.sys matches 0
execute at @a[tag=dw_hb2,limit=1] run tp @a[tag=dw_hb2,limit=1] ~ ~20 ~
function gallery:hb_wave_edge
execute store result score #q_hb2 dw.sys run bossbar get gallery:hb_wave_edge players
assert score #q_hb2 dw.sys matches 0
execute store result score #t_hb2 dw.sys run bossbar get gallery:hb_wave_edge visible
assert score #t_hb2 dw.sys matches 1
kill @e[tag=dw_wave_edge]
function gallery:hb_wave_edge
execute store result score #u_hb2 dw.sys run bossbar get gallery:hb_wave_edge visible
assert score #u_hb2 dw.sys matches 0
tag @e[tag=dw_hb2_chip] remove dw_hb2_chip
kill @e[tag=dw_wave_edge]
kill @e[tag=dw_wave_muster]
scoreboard players set #wseat_muster dw.sys 0
tag @a[tag=dw_hb2,limit=1] remove dw_hb2
