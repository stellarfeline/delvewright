execute if score #wipe dw.sys matches 1 run function gallery:party_reseat
execute if score #party dw.f_hall_open matches 1 unless score #party dw.f_hall_sealed matches 1 if score #party dw.s_labels_read matches ..9 run tellraw @s {"fallback":"The hearth takes the chill off.","translate":"delve.gallery.fx.near-hall.done.1.rest.0.narrate"}
function gallery:asm_rearm_arm
