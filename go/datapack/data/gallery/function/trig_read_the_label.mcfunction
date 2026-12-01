scoreboard players set #trig_read_the_label dw.sys 1
execute unless score #party dw.f_hall_sealed matches 1 if score #party dw.s_labels_read matches ..9 run tellraw @s {"fallback":"The label under the case reads: every surface, written once.","translate":"delve.gallery.fx.trig.read-the-label.0.narrate"}
scoreboard players set #jr_take_the_emeralds.1 dw.guide 1
scoreboard players add #epoch dw.guide 1
function gallery:count/mark
execute as @a at @s run function gallery:count/cheer
execute as @e[tag=dw_actor_hall_usher] at @s run function gallery:count/bow
