#> The Gallery: lethal volume `lethal/works-pen`, dealt by the content, tags the members it catches and no other (spec-0148 §10)
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
tag @p add dw_lethc_works_pen
tp @a[tag=dw_lethc_works_pen,limit=1] 521.5 65 172.5
execute store result score #in_lc dw.sys if entity @a[tag=dw_lethc_works_pen,x=521,dx=0,y=65,dy=0,z=172,dz=0]
assert score #in_lc dw.sys matches 1
function gallery:lethal_works_pen_caught
execute store result score #held_lc dw.sys if entity @a[tag=dw_lethc_works_pen,tag=dw_caught_works_pen]
assert score #held_lc dw.sys matches 1
tp @a[tag=dw_lethc_works_pen,limit=1] 523.5 65 172.5
function gallery:lethal_works_pen_caught
execute store result score #held_lc dw.sys if entity @a[tag=dw_lethc_works_pen,tag=dw_caught_works_pen]
assert score #held_lc dw.sys matches 0
tag @a remove dw_caught_works_pen
tag @a remove dw_lethc_works_pen
