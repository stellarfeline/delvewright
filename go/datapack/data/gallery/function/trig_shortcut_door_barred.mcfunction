scoreboard players set #trig_shortcut_door_barred dw.sys 1
execute unless score #party dw.f_hall_sealed matches 1 if score #party dw.s_labels_read matches ..9 run title @s actionbar {"fallback":"The side door is barred from the other side.","translate":"delve.gallery.fx.trig.shortcut-door-barred.0.narrate"}
