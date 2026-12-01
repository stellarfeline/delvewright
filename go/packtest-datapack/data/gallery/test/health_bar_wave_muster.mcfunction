#> The Gallery: the health bar over wave `wave/muster` shows the fight to a player in range, follows its health, and hides when it is over (spec-0073)
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
tag @p add dw_hb0
kill @e[tag=dw_wave_muster]
scoreboard players set #wseat_muster dw.sys 0
kill @e[tag=dw_wave_muster]
tag @e[tag=dw_hb0_chip] remove dw_hb0_chip
scoreboard players set #pn_muster dw.sys 1
function gallery:spawn_muster_party
execute at @a[tag=dw_hb0,limit=1] run tp @a[tag=dw_hb0,limit=1] ~ ~200 ~
execute at @a[tag=dw_hb0,limit=1] run tp @e[tag=dw_wave_muster,nbt=!{Health:0.0f}] ~ ~ ~
function gallery:hb_wave_muster
execute store result score #p_hb0 dw.sys run bossbar get gallery:hb_wave_muster players
assert score #p_hb0 dw.sys matches 1
execute store result score #s_hb0 dw.sys run bossbar get gallery:hb_wave_muster visible
assert score #s_hb0 dw.sys matches 1
execute store result score #v_hb0 dw.sys run bossbar get gallery:hb_wave_muster value
execute store result score #m_hb0 dw.sys run bossbar get gallery:hb_wave_muster max
assert score #m_hb0 dw.sys matches 1..
scoreboard players operation #e_hb0 dw.sys = #v_hb0 dw.sys
scoreboard players operation #e_hb0 dw.sys -= #m_hb0 dw.sys
assert score #e_hb0 dw.sys matches 0
execute as @e[tag=dw_wave_muster,nbt=!{Health:0.0f}] store result score @s dw.sys run attribute @s minecraft:max_health base get 1
scoreboard players set #x_hb0 dw.sys 0
scoreboard players operation #x_hb0 dw.sys += @e[tag=dw_wave_muster,nbt=!{Health:0.0f}] dw.sys
scoreboard players reset @e[tag=dw_wave_muster,nbt=!{Health:0.0f}] dw.sys
scoreboard players operation #x_hb0 dw.sys -= #m_hb0 dw.sys
assert score #x_hb0 dw.sys matches 0
tag @e[tag=dw_wave_muster,nbt=!{Health:0.0f},limit=1] add dw_hb0_chip
execute store result score #h_hb0 dw.sys run data get entity @e[tag=dw_hb0_chip,limit=1] Health 1
data modify entity @e[tag=dw_hb0_chip,limit=1] Health set value 1.0f
function gallery:hb_wave_muster
execute store result score #w_hb0 dw.sys run bossbar get gallery:hb_wave_muster value
scoreboard players operation #d_hb0 dw.sys = #v_hb0 dw.sys
scoreboard players operation #d_hb0 dw.sys -= #w_hb0 dw.sys
scoreboard players operation #d_hb0 dw.sys -= #h_hb0 dw.sys
scoreboard players add #d_hb0 dw.sys 1
assert score #d_hb0 dw.sys matches 0
execute at @a[tag=dw_hb0,limit=1] run tp @a[tag=dw_hb0,limit=1] ~ ~20 ~
function gallery:hb_wave_muster
execute store result score #q_hb0 dw.sys run bossbar get gallery:hb_wave_muster players
assert score #q_hb0 dw.sys matches 0
execute store result score #t_hb0 dw.sys run bossbar get gallery:hb_wave_muster visible
assert score #t_hb0 dw.sys matches 1
function gallery:bonfire_rest_0
execute at @e[tag=dw_wave_muster,nbt=!{Health:0.0f},limit=1] run tp @a[tag=dw_hb0,limit=1] ~ ~ ~
function gallery:hb_wave_muster
execute store result score #r_hb0 dw.sys run bossbar get gallery:hb_wave_muster value
execute store result score #n_hb0 dw.sys run bossbar get gallery:hb_wave_muster max
assert score #n_hb0 dw.sys matches 1..
scoreboard players operation #r_hb0 dw.sys -= #n_hb0 dw.sys
assert score #r_hb0 dw.sys matches 0
kill @e[tag=dw_wave_muster]
function gallery:hb_wave_muster
execute store result score #u_hb0 dw.sys run bossbar get gallery:hb_wave_muster visible
assert score #u_hb0 dw.sys matches 0
tag @e[tag=dw_hb0_chip] remove dw_hb0_chip
kill @e[tag=dw_wave_muster]
kill @e[tag=dw_wave_muster]
scoreboard players set #wseat_muster dw.sys 0
tag @a[tag=dw_hb0,limit=1] remove dw_hb0
