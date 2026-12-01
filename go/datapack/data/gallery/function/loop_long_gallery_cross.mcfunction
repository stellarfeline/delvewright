execute if score #party dw.s_gallery_crossings matches 1 run setblock 29 76 23 minecraft:lantern[hanging=true]
execute if score #party dw.s_gallery_crossings matches 1 run setblock 29 76 17 minecraft:lantern[hanging=true]
execute if score #party dw.s_gallery_crossings matches 1 run setblock 29 76 11 minecraft:lantern[hanging=true]
execute if score #party dw.s_gallery_crossings matches 1 run setblock 29 76 5 minecraft:lantern[hanging=true]
function gallery:count/mark
execute as @a at @s run function gallery:count/cheer
execute as @e[tag=dw_actor_hall_usher] at @s run function gallery:count/bow
