scoreboard players set @s dw.st_grace 0
execute if score #party dw.f_hall_open matches 1 unless score #party dw.f_hall_sealed matches 1 if score #party dw.s_labels_read matches ..9 run title @s title {"text":" "}
execute if score #party dw.f_hall_open matches 1 unless score #party dw.f_hall_sealed matches 1 if score #party dw.s_labels_read matches ..9 run title @s subtitle {"fallback":"Seen.","translate":"delve.gallery.fx.far-hall.oc.clear-the-muster.15.caught.0.narrate"}
