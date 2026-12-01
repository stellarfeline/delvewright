execute unless score #party dw.f_hall_sealed matches 1 if score #party dw.s_labels_read matches ..9 run function gallery:stk_drop_tokens
execute unless score #party dw.f_hall_sealed matches 1 unless score #party dw.f_muster_cleared matches 1 if score #party dw.s_labels_read matches ..9 run title @s actionbar {"fallback":"The hall puts you back at the hearth.","translate":"delve.gallery.fx.death.1.narrate"}
execute unless score #party dw.f_hall_sealed matches 1 run function gallery:stk_drop_relics
function gallery:stk_drop_toll
function gallery:stk_drop_keepsake
execute if score #party dw.f_muster_cleared matches 1 unless score #party dw.f_hall_sealed matches 1 run title @s actionbar {"fallback":"The hall puts you back where the muster stood.","translate":"delve.gallery.fx.death.5.narrate"}
function gallery:count/mark
execute as @a at @s run function gallery:count/cheer
execute as @e[tag=dw_actor_hall_usher] at @s run function gallery:count/bow
