#> The Gallery: lethal volume `lethal/east-pit`, dealt by the content, tags the members it catches and no other (spec-0148 §10)
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
tag @p add dw_lethc_east_pit
tp @a[tag=dw_lethc_east_pit,limit=1] 29.5 67 1.5
execute store result score #in_lc dw.sys if entity @a[tag=dw_lethc_east_pit,x=29,dx=0,y=65,dy=4,z=1,dz=0]
assert score #in_lc dw.sys matches 1
function gallery:lethal_east_pit_caught
execute store result score #held_lc dw.sys if entity @a[tag=dw_lethc_east_pit,tag=dw_caught_east_pit]
assert score #held_lc dw.sys matches 1
tp @a[tag=dw_lethc_east_pit,limit=1] 31.5 67 1.5
function gallery:lethal_east_pit_caught
execute store result score #held_lc dw.sys if entity @a[tag=dw_lethc_east_pit,tag=dw_caught_east_pit]
assert score #held_lc dw.sys matches 0
tag @a remove dw_caught_east_pit
tag @a remove dw_lethc_east_pit
