execute store result score #party dw.s_muster_mustered if entity @e[tag=dw_wave_muster,x=12,dx=6,y=66,dy=2,z=16,dz=6,tag=!dw_fixture]
execute store result score #party dw.s_usher_at_the_door if entity @e[tag=dw_actor_hall_usher,type=!minecraft:interaction,x=11,dx=4,y=66,dy=2,z=3,dz=4,tag=!dw_fixture]
execute store result score #party dw.s_copyist_at_the_desk if entity @e[tag=dw_npc_copyist,type=!minecraft:interaction,x=11,dx=4,y=66,dy=2,z=3,dz=4,tag=!dw_fixture]
execute store result score #party dw.s_villagers_about if entity @e[type=minecraft:villager,x=7,dx=12,y=65,dy=4,z=1,dz=8,tag=!dw_fixture]
scoreboard players set #party dw.s_aboard_the_gull 0
execute as @a[x=511,dx=10,y=63,dy=4,z=129,dz=34,tag=!dw_cutscene] on vehicle if entity @s[tag=dw_vehicle_yard_skiff] run scoreboard players add #party dw.s_aboard_the_gull 1
schedule function gallery:census_tick 10t replace
