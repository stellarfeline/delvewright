#> The Gallery: `teleport_95777af0985f72ea` moves EVERYTHING in its volume — no type is exempt (spec-0031)
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
kill @e[tag=dw_tptest_95777af0985f72ea]
summon minecraft:zombie 11.5 67 25.5 {Tags:["dw_tptest_95777af0985f72ea"],NoAI:1b,Silent:1b,PersistenceRequired:1b}
summon minecraft:interaction 11.5 67 25.5 {Tags:["dw_tptest_95777af0985f72ea"],width:1.0f,height:2.0f}
summon minecraft:marker 11.5 67 25.5 {Tags:["dw_tptest_95777af0985f72ea"]}
summon minecraft:text_display 11.5 67 25.5 {Tags:["dw_tptest_95777af0985f72ea"]}
summon minecraft:item 11.5 67 25.5 {Tags:["dw_tptest_95777af0985f72ea"],Item:{id:"minecraft:stone",count:1}}
execute store result score #tp_in_95777af0985f72ea dw.sys if entity @e[tag=dw_tptest_95777af0985f72ea,x=10,dx=2,y=66,dy=2,z=24,dz=2]
assert score #tp_in_95777af0985f72ea dw.sys matches 5
dummy dwtpi1 spawn
dummy dwtpo1 spawn
tp @a[name=dwtpi1,limit=1] 11.5 67 25.5
tp @a[name=dwtpo1,limit=1] 15.5 67 25.5
summon minecraft:marker 15.5 67 25.5 {Tags:["dw_tptest_95777af0985f72ea","dw_tptest_95777af0985f72ea_stay"]}
function gallery:teleport_95777af0985f72ea
execute store result score #tp_left_95777af0985f72ea dw.sys if entity @e[tag=dw_tptest_95777af0985f72ea,x=10,dx=2,y=66,dy=2,z=24,dz=2]
assert score #tp_left_95777af0985f72ea dw.sys matches 0
execute positioned 5.5 67.0 9.5 store success score #tp_pin_95777af0985f72ea dw.sys if entity @a[name=dwtpi1,distance=..0.5]
assert score #tp_pin_95777af0985f72ea dw.sys matches 1
execute at @a[name=dwtpo1,limit=1] store success score #tp_pout_95777af0985f72ea dw.sys if entity @e[type=minecraft:marker,tag=dw_tptest_95777af0985f72ea_stay,distance=..0.01]
assert score #tp_pout_95777af0985f72ea dw.sys matches 1
dummy dwtpi1 leave
dummy dwtpo1 leave
kill @e[tag=dw_tptest_95777af0985f72ea]
