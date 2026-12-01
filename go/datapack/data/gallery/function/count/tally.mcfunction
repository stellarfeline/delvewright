# One turn of the count: who stands in the hall, whether the Curator is there, whether the pedestal is clear.
scoreboard players add #rounds gallery.count 1
execute store result score #in_hall gallery.count if entity @a[x=0,dx=30,y=64,dy=13,z=0,dz=30]
execute if entity @e[tag=dw_npc_curator,type=!minecraft:interaction,limit=1] run scoreboard players add #curator gallery.count 1
execute if block 15 67 9 #gallery:count/open_air run scoreboard players add #clear gallery.count 1
execute store success score #unchanged gallery.count if blocks 0 64 0 30 77 30 15 67 9 all
# The story's own variables, read by name: a flag reads 1 once set; a datum reads its value; a condition reads 1 while it holds.
execute if score #party dw.f_hall_open matches 1 run scoreboard players add #hall_open_turns gallery.count 1
execute store result score #crossings_seen gallery.count run scoreboard players get #party dw.s_gallery_crossings
execute if score #party dw.c_hall_unsealed matches 1 run scoreboard players add #unsealed_turns gallery.count 1
