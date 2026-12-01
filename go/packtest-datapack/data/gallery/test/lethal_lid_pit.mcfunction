#> The Gallery: lethal volume `lethal/lid-pit` kills what enters it (spec-0031)
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
kill @e[tag=dw_lethtest_lid_pit]
summon minecraft:zombie 8.5 67 5.5 {Tags:["dw_lethtest_lid_pit"],NoAI:1b,Silent:1b,PersistenceRequired:1b,Health:20f}
execute store result score #in_leth dw.sys if entity @e[tag=dw_lethtest_lid_pit,x=8,dx=0,y=67,dy=0,z=5,dz=0]
assert score #in_leth dw.sys matches 1
scoreboard players set #party dw.f_lid_fell 1
scoreboard players set #party dw.f_lid_fell 1
function gallery:lethal_lid_pit_tick
execute store result score #hp_leth dw.sys run data get entity @e[tag=dw_lethtest_lid_pit,limit=1] Health 100
assert score #hp_leth dw.sys matches ..0
kill @e[tag=dw_lethtest_lid_pit]
scoreboard players reset #party dw.f_lid_fell
scoreboard players reset #party dw.f_lid_fell
