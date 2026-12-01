scoreboard players set #trapfire_chest dw.sys 1
execute unless score #party dw.f_hall_sealed matches 1 if score #party dw.s_labels_read matches ..9 run tellraw @a {"fallback":"The chest was not the exhibit.","translate":"delve.gallery.fx.trap.chest.0.narrate"}
