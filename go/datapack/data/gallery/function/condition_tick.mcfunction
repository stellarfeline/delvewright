execute unless entity @a[tag=dw_cutscene] run scoreboard players set #party dw.c_muster_mustered 0
execute unless entity @a[tag=dw_cutscene] if score #party dw.s_muster_mustered matches 1.. run scoreboard players set #party dw.c_muster_mustered 1
execute unless entity @a[tag=dw_cutscene] run scoreboard players set #party dw.c_aboard_the_gull 0
execute unless entity @a[tag=dw_cutscene] if score #party dw.s_aboard_the_gull matches 1.. run scoreboard players set #party dw.c_aboard_the_gull 1
execute unless entity @a[tag=dw_cutscene] run scoreboard players set #party dw.c_hall_unsealed 0
execute unless entity @a[tag=dw_cutscene] unless score #party dw.f_hall_sealed matches 1 run scoreboard players set #party dw.c_hall_unsealed 1
execute unless entity @a[tag=dw_cutscene] run scoreboard players set #party dw.c_labels_unread 0
execute unless entity @a[tag=dw_cutscene] if score #party dw.s_labels_read matches ..9 run scoreboard players set #party dw.c_labels_unread 1
execute unless entity @a[tag=dw_cutscene] run scoreboard players set #party dw.c_lid_fell 0
execute unless entity @a[tag=dw_cutscene] if score #party dw.f_lid_fell matches 1 run scoreboard players set #party dw.c_lid_fell 1
execute unless entity @a[tag=dw_cutscene] run scoreboard players set #party dw.c_hall_opened 0
execute unless entity @a[tag=dw_cutscene] if score #party dw.f_hall_open matches 1 run scoreboard players set #party dw.c_hall_opened 1
execute unless entity @a[tag=dw_cutscene] run scoreboard players set #party dw.c_muster_cleared 0
execute unless entity @a[tag=dw_cutscene] if score #party dw.f_muster_cleared matches 1 run scoreboard players set #party dw.c_muster_cleared 1
execute as @a[tag=!dw_cutscene] at @s run scoreboard players set @s dw.c_seal_raised_in_the_hall 0
execute as @a[tag=!dw_cutscene] at @s if entity @s[x=0,dx=30,y=64,dy=13,z=0,dz=30] if items entity @s weapon.mainhand minecraft:paper run scoreboard players set @s dw.c_seal_raised_in_the_hall 1
execute unless entity @a[tag=dw_cutscene] run scoreboard players set #party dw.c_count_kept 0
execute unless entity @a[tag=dw_cutscene] if score #marks gallery.count matches 3.. run scoreboard players set #party dw.c_count_kept 1
execute unless entity @a[tag=dw_cutscene] run scoreboard players set #party dw.c_spark_landed 0
execute unless entity @a[tag=dw_cutscene] if score #strikes gallery.strikes matches 1.. run scoreboard players set #party dw.c_spark_landed 1
execute unless entity @a[tag=dw_cutscene] run scoreboard players set #party dw.c_works_plate_pressed 0
execute unless entity @a[tag=dw_cutscene] if block 517 65 175 minecraft:stone_pressure_plate[powered=true] run scoreboard players set #party dw.c_works_plate_pressed 1
execute unless entity @a[tag=dw_cutscene] run scoreboard players set #party dw.c_works_levers 0
execute unless entity @a[tag=dw_cutscene] if block 514 65 168 minecraft:lever[powered=true] if block 514 65 170 minecraft:lever[powered=true] unless block 514 65 172 minecraft:lever[powered=true] run scoreboard players set #party dw.c_works_levers 1
execute unless entity @a[tag=dw_cutscene] run scoreboard players set #party dw.c_works_target_hit 0
execute unless entity @a[tag=dw_cutscene] if block 516 67 181 minecraft:target[power=15] run scoreboard players set #party dw.c_works_target_hit 1
