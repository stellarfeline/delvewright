execute unless score #party dw.f_hall_sealed matches 1 if score #party dw.s_labels_read matches ..9 run tellraw @s {"fallback":"You come to at the hearth.","translate":"delve.gallery.fx.dlg.curator.curator-root.1.3.respawn.0.narrate"}
function gallery:count/mark
execute as @a at @s run function gallery:count/cheer
execute as @e[tag=dw_actor_hall_usher] at @s run function gallery:count/bow
