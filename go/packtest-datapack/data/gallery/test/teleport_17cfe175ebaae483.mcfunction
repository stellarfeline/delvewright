#> The Gallery: `teleport_17cfe175ebaae483` moves EVERYTHING in its volume — no type is exempt (spec-0031)
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
kill @e[tag=dw_tptest_17cfe175ebaae483]
summon minecraft:zombie 15.5 67 24.5 {Tags:["dw_tptest_17cfe175ebaae483"],NoAI:1b,Silent:1b,PersistenceRequired:1b}
summon minecraft:interaction 15.5 67 24.5 {Tags:["dw_tptest_17cfe175ebaae483"],width:1.0f,height:2.0f}
summon minecraft:marker 15.5 67 24.5 {Tags:["dw_tptest_17cfe175ebaae483"]}
summon minecraft:text_display 15.5 67 24.5 {Tags:["dw_tptest_17cfe175ebaae483"]}
summon minecraft:item 15.5 67 24.5 {Tags:["dw_tptest_17cfe175ebaae483"],Item:{id:"minecraft:stone",count:1}}
execute store result score #tp_in_17cfe175ebaae483 dw.sys if entity @e[tag=dw_tptest_17cfe175ebaae483,x=13,dx=4,y=65,dy=4,z=23,dz=2]
assert score #tp_in_17cfe175ebaae483 dw.sys matches 5
dummy dwtpi0 spawn
dummy dwtpo0 spawn
tp @a[name=dwtpi0,limit=1] 15.5 67 24.5
tp @a[name=dwtpo0,limit=1] 20.5 67 24.5
summon minecraft:marker 20.5 67 24.5 {Tags:["dw_tptest_17cfe175ebaae483","dw_tptest_17cfe175ebaae483_stay"]}
function gallery:teleport_17cfe175ebaae483
execute store result score #tp_left_17cfe175ebaae483 dw.sys if entity @e[tag=dw_tptest_17cfe175ebaae483,x=13,dx=4,y=65,dy=4,z=23,dz=2]
assert score #tp_left_17cfe175ebaae483 dw.sys matches 0
execute positioned 14.5 67.0 27.5 store success score #tp_pin_17cfe175ebaae483 dw.sys if entity @a[name=dwtpi0,distance=..0.5]
assert score #tp_pin_17cfe175ebaae483 dw.sys matches 1
execute at @a[name=dwtpo0,limit=1] store success score #tp_pout_17cfe175ebaae483 dw.sys if entity @e[type=minecraft:marker,tag=dw_tptest_17cfe175ebaae483_stay,distance=..0.01]
assert score #tp_pout_17cfe175ebaae483 dw.sys matches 1
dummy dwtpi0 leave
dummy dwtpo0 leave
kill @e[tag=dw_tptest_17cfe175ebaae483]
