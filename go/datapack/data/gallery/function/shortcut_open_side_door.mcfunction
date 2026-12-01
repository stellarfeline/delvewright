scoreboard players set #sc_side_door dw.sys 1
fill 14 67 15 15 69 15 minecraft:air replace minecraft:iron_bars
kill @e[tag=dw_gate_shortcut_door]
execute if score #party dw.f_hall_open matches 1 unless score #party dw.f_hall_sealed matches 1 if score #party dw.s_labels_read matches ..9 run tellraw @a {"fallback":"The side door is barred no longer.","translate":"delve.gallery.fx.sc.side-door.0.narrate"}
function gallery:count/mark
execute as @a at @s run function gallery:count/cheer
execute as @e[tag=dw_actor_hall_usher] at @s run function gallery:count/bow
