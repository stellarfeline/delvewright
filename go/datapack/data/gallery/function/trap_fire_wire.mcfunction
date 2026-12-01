scoreboard players set #trapfire_wire dw.sys 1
execute unless score #party dw.f_hall_sealed matches 1 if score #party dw.s_labels_read matches ..9 as @a[x=2,dx=6,y=64,dy=6,z=19,dz=6,tag=!dw_cutscene] run damage @s 6 minecraft:explosion
