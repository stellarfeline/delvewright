scoreboard players set #party dw.q_far_hall 1
execute if score #party dw.f_hall_open matches 1 unless score #party dw.f_hall_sealed matches 1 if score #party dw.s_labels_read matches ..9 run scoreboard players set #party dw.f_hall_sealed 1
spawnpoint @a 10 67 5
data modify storage dw:cp pos set value [10, 67, 5]
scoreboard players set #cp dw.sys 3
execute if score #party dw.s_hearth_struck matches 1.. run function gallery:campaign_complete
execute if score #party dw.f_hall_open matches 1 if score #party dw.s_labels_read matches ..9 run function gallery:spawn_lane
execute if score #party dw.s_hearth_struck matches ..0 run function gallery:campaign_complete
execute if score #party dw.f_read_the_label matches 1 run tellraw @a {"fallback":"The curator's label stays with you: you read it end to end.","translate":"delve.gallery.fx.far-hall.done.5.narrate"}
execute if score #party dw.f_saw_the_reliquary matches 1 run tellraw @a {"fallback":"Somewhere behind you the reliquary keeps what you saw in it.","translate":"delve.gallery.fx.far-hall.done.6.narrate"}
function gallery:cs_exit_2_2_0f7d6c1c_then_5badfe63
execute if score #party dw.f_loft_went_dark matches 1 run tellraw @a {"fallback":"The mezzanine stayed dark behind you; nobody climbed to it in time.","translate":"delve.gallery.fx.far-hall.done.8.narrate"}
