#> The Gallery: `teleport_3bdd9629936873ea` moves EVERYTHING in its volume — no type is exempt (spec-0031)
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
kill @e[tag=dw_tptest_3bdd9629936873ea]
summon minecraft:zombie 9.5 69 21.5 {Tags:["dw_tptest_3bdd9629936873ea"],NoAI:1b,Silent:1b,PersistenceRequired:1b}
summon minecraft:interaction 9.5 69 21.5 {Tags:["dw_tptest_3bdd9629936873ea"],width:1.0f,height:2.0f}
summon minecraft:marker 9.5 69 21.5 {Tags:["dw_tptest_3bdd9629936873ea"]}
summon minecraft:text_display 9.5 69 21.5 {Tags:["dw_tptest_3bdd9629936873ea"]}
summon minecraft:item 9.5 69 21.5 {Tags:["dw_tptest_3bdd9629936873ea"],Item:{id:"minecraft:stone",count:1}}
execute store result score #tp_in_3bdd9629936873ea dw.sys if entity @e[tag=dw_tptest_3bdd9629936873ea,x=8,dx=2,y=68,dy=2,z=20,dz=2]
assert score #tp_in_3bdd9629936873ea dw.sys matches 5
dummy dwtpi2 spawn
dummy dwtpo2 spawn
tp @a[name=dwtpi2,limit=1] 9.5 69 21.5
tp @a[name=dwtpo2,limit=1] 13.5 69 21.5
summon minecraft:marker 13.5 69 21.5 {Tags:["dw_tptest_3bdd9629936873ea","dw_tptest_3bdd9629936873ea_stay"]}
function gallery:teleport_3bdd9629936873ea
execute store result score #tp_left_3bdd9629936873ea dw.sys if entity @e[tag=dw_tptest_3bdd9629936873ea,x=8,dx=2,y=68,dy=2,z=20,dz=2]
assert score #tp_left_3bdd9629936873ea dw.sys matches 0
execute positioned 2.5 67.0 27.5 store success score #tp_pin_3bdd9629936873ea dw.sys if entity @a[name=dwtpi2,distance=..0.5]
assert score #tp_pin_3bdd9629936873ea dw.sys matches 1
execute at @a[name=dwtpo2,limit=1] store success score #tp_pout_3bdd9629936873ea dw.sys if entity @e[type=minecraft:marker,tag=dw_tptest_3bdd9629936873ea_stay,distance=..0.01]
assert score #tp_pout_3bdd9629936873ea dw.sys matches 1
dummy dwtpi2 leave
dummy dwtpo2 leave
kill @e[tag=dw_tptest_3bdd9629936873ea]
