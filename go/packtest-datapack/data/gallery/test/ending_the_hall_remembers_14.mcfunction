#> The Gallery: `ending/the-hall-remembers` in world/14 leaves the world it says it left — every aftermath effect of its final scene observed after the scene (spec-0108 §6.2)
# @environment gallery:solo/ending_the_hall_remembers_14
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
tag @p add dw_endtest_the_hall_remembers_14
scoreboard players set #party dw.f_hall_open 1
scoreboard players set #party dw.f_hall_sealed 0
scoreboard players set #party dw.f_loft_went_dark 0
scoreboard players set #party dw.f_read_the_label 0
scoreboard players set #party dw.f_saw_the_reliquary 1
scoreboard players set #party dw.s_hearth_struck 1
scoreboard players set #party dw.s_labels_read 2
kill @e[tag=dw_wave_lane]
kill @e[tag=dw_endbody_the_hall_remembers_14_3]
summon minecraft:zombie 11.5 67 25.5 {Tags:["dw_endbody_the_hall_remembers_14_3"],NoAI:1b,Silent:1b,PersistenceRequired:1b,Invulnerable:1b}
execute store result score #end_the_hall_remembers_14_3_in dw.sys if entity @e[tag=dw_endbody_the_hall_remembers_14_3,x=10,dx=2,y=66,dy=2,z=24,dz=2]
assert score #end_the_hall_remembers_14_3_in dw.sys matches 1
setblock 10 67 24 minecraft:bedrock
setblock 12 67 26 minecraft:bedrock
function gallery:complete_q_far_hall
schedule clear gallery:cs_tick_exit_2_2_0f7d6c1c_then_5badfe63
function gallery:cs_end_exit_2_2_0f7d6c1c_then_5badfe63
assert score #party dw.f_hall_sealed matches 1
execute store success score #end_the_hall_remembers_14_1 dw.sys if data storage dw:cp {pos:[10,67,5]}
assert score #end_the_hall_remembers_14_1 dw.sys matches 1
execute store result score #end_the_hall_remembers_14_2 dw.sys if entity @e[tag=dw_wave_lane]
assert score #end_the_hall_remembers_14_2 dw.sys matches 1..
execute store result score #end_the_hall_remembers_14_3_left dw.sys if entity @e[tag=dw_endbody_the_hall_remembers_14_3,x=10,dx=2,y=66,dy=2,z=24,dz=2]
assert score #end_the_hall_remembers_14_3_left dw.sys matches 0
execute store result score #end_the_hall_remembers_14_3_at dw.sys if entity @e[tag=dw_endbody_the_hall_remembers_14_3,x=5.5,y=67,z=9.5,distance=..1.5]
assert score #end_the_hall_remembers_14_3_at dw.sys matches 1
assert block 10 67 24 minecraft:moss_carpet
assert block 12 67 26 minecraft:moss_carpet
execute store result score #end_the_hall_remembers_14_5 dw.sys run time query daytime
assert score #end_the_hall_remembers_14_5 dw.sys matches 12782
kill @e[tag=dw_wave_lane]
kill @e[tag=dw_endbody_the_hall_remembers_14_3]
time set 108959
