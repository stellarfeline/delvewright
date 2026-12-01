scoreboard players set #xnew dw.sys 0
execute if score #cp dw.sys matches 0.. unless score #cp dw.sys = #xcp dw.sys run scoreboard players set #xnew dw.sys 1
execute if score #xnew dw.sys matches 1 if score #cp dw.sys matches 0 run function gallery:cp_seat_0
execute if score #xnew dw.sys matches 1 if score #cp dw.sys matches 1 run function gallery:cp_seat_1
execute if score #xnew dw.sys matches 1 if score #cp dw.sys matches 2 run function gallery:cp_seat_2
execute if score #xnew dw.sys matches 1 if score #cp dw.sys matches 3 run function gallery:cp_seat_3
execute if score #xnew dw.sys matches 1 if score #cp dw.sys matches 4 run function gallery:cp_seat_4
execute if score #xnew dw.sys matches 1 if score #cp dw.sys matches 5 run function gallery:cp_seat_5
execute if score #xnew dw.sys matches 1 if score #cp dw.sys matches 6 run function gallery:cp_seat_6
execute if score #xnew dw.sys matches 0 if score #xto dw.sys matches 1 run tp @s 15.5 67.0 2.5
execute if score #xnew dw.sys matches 0 if score #xto dw.sys matches 2 run tp @s 517.5 65.0 4.5
scoreboard players operation @s dw.xc = #party dw.xc
scoreboard players set @s dw.xd 0
