execute if score #cp dw.sys matches 0 run function gallery:cp_seat_0
execute if score #cp dw.sys matches 1 run function gallery:cp_seat_1
execute if score #cp dw.sys matches 2 run function gallery:cp_seat_2
execute if score #cp dw.sys matches 3 run function gallery:cp_seat_3
execute if score #cp dw.sys matches 4 run function gallery:cp_seat_4
execute if score #cp dw.sys matches 5 run function gallery:cp_seat_5
execute if score #cp dw.sys matches 6 run function gallery:cp_seat_6
execute if score #cp dw.sys matches 0 run function gallery:cp_on_respawn_0
execute if score #cp dw.sys matches 3 run function gallery:cp_on_respawn_3
execute if score #cp dw.sys matches 5 run function gallery:cp_on_respawn_5
execute if score #cp dw.sys matches 6 run function gallery:cp_on_respawn_6
scoreboard players set #wipe dw.sys 0
tag @s remove dw_wiped
