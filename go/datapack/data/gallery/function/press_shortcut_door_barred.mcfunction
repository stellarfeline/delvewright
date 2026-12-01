advancement revoke @s only gallery:press_shortcut_door_barred
execute unless score #party dw.f_hall_sealed matches 1 if score #party dw.f_hall_open matches 1 unless score #sc_side_door dw.sys matches 1 if entity @s[x=6,y=59,z=7,dx=17,dy=18,dz=7] run function gallery:trig_shortcut_door_barred
