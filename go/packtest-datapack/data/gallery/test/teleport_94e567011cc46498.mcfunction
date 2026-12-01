#> The Gallery: `teleport_94e567011cc46498` moves EVERYTHING in its volume — no type is exempt (spec-0031)
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
kill @e[tag=dw_tptest_94e567011cc46498]
summon minecraft:zombie 2.5 67 27.5 {Tags:["dw_tptest_94e567011cc46498"],NoAI:1b,Silent:1b,PersistenceRequired:1b}
summon minecraft:interaction 2.5 67 27.5 {Tags:["dw_tptest_94e567011cc46498"],width:1.0f,height:2.0f}
summon minecraft:marker 2.5 67 27.5 {Tags:["dw_tptest_94e567011cc46498"]}
summon minecraft:text_display 2.5 67 27.5 {Tags:["dw_tptest_94e567011cc46498"]}
summon minecraft:item 2.5 67 27.5 {Tags:["dw_tptest_94e567011cc46498"],Item:{id:"minecraft:stone",count:1}}
execute store result score #tp_in_94e567011cc46498 dw.sys if entity @e[tag=dw_tptest_94e567011cc46498,x=1,dx=2,y=66,dy=2,z=26,dz=2]
assert score #tp_in_94e567011cc46498 dw.sys matches 5
dummy dwtpi3 spawn
dummy dwtpo3 spawn
tp @a[name=dwtpi3,limit=1] 2.5 67 27.5
tp @a[name=dwtpo3,limit=1] 6.5 67 27.5
summon minecraft:marker 6.5 67 27.5 {Tags:["dw_tptest_94e567011cc46498","dw_tptest_94e567011cc46498_stay"]}
function gallery:teleport_94e567011cc46498
execute store result score #tp_left_94e567011cc46498 dw.sys if entity @e[tag=dw_tptest_94e567011cc46498,x=1,dx=2,y=66,dy=2,z=26,dz=2]
assert score #tp_left_94e567011cc46498 dw.sys matches 0
execute positioned 11.5 67.0 25.5 store success score #tp_pin_94e567011cc46498 dw.sys if entity @a[name=dwtpi3,distance=..0.5]
assert score #tp_pin_94e567011cc46498 dw.sys matches 1
execute at @a[name=dwtpo3,limit=1] store success score #tp_pout_94e567011cc46498 dw.sys if entity @e[type=minecraft:marker,tag=dw_tptest_94e567011cc46498_stay,distance=..0.01]
assert score #tp_pout_94e567011cc46498 dw.sys matches 1
dummy dwtpi3 leave
dummy dwtpo3 leave
kill @e[tag=dw_tptest_94e567011cc46498]
