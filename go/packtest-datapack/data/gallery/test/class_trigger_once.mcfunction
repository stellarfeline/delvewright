#> The Gallery: the class trigger is one-shot — a second `/trigger dw.class` cannot re-class or warp
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
scoreboard players reset @s dw.class
scoreboard players reset @s dw.classed
execute as @s run function gallery:class_arm
execute store success score #cls_arm1 dw.sys run trigger dw.class set 1
assert score #cls_arm1 dw.sys matches 1
function gallery:class_apply_wanderer
execute store success score #cls_taken dw.sys if score @s dw.classed matches 1
assert score #cls_taken dw.sys matches 1
execute store success score #cls_left dw.sys if score @s dw.class matches -2147483648..
assert score #cls_left dw.sys matches 0
tp @s 47 67 2
execute store result score #cls_x dw.sys run data get entity @s Pos[0] 1
assert score #cls_x dw.sys matches 47
execute as @s run function gallery:class_arm
execute store success score #cls_arm2 dw.sys run trigger dw.class set 2
assert score #cls_arm2 dw.sys matches 0
execute store success score #cls_left2 dw.sys if score @s dw.class matches -2147483648..
assert score #cls_left2 dw.sys matches 0
execute store success score #cls_still dw.sys if score @s dw.classed matches 1
assert score #cls_still dw.sys matches 1
execute store result score #cls_x2 dw.sys run data get entity @s Pos[0] 1
assert score #cls_x2 dw.sys matches 47
execute store success score #cls_worn dw.sys if entity @s[tag=dw_class_wanderer]
assert score #cls_worn dw.sys matches 1
execute store success score #cls_other dw.sys if entity @s[tag=dw_class_warder]
assert score #cls_other dw.sys matches 0
scoreboard players reset #kit_wanderer_2 dw.sys
