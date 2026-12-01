scoreboard players set #trig_skip_the_label dw.sys 1
execute unless score #party dw.f_hall_sealed matches 1 if score #party dw.s_labels_read matches ..9 run tellraw @a {"fallback":"The Warden does not answer a blow.","translate":"delve.gallery.fx.trig.skip-the-label.0.narrate"}
