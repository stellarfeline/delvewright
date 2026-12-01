execute unless score #tgdis_inner_door dw.sys matches 1 as @a[x=19,dx=1,y=67,dy=2,z=15,dz=0,tag=!dw_cutscene] run damage @s 1000 minecraft:generic
execute unless score #tgdis_inner_door dw.sys matches 1 run fill 19 67 15 20 69 15 minecraft:iron_bars
execute unless score #tgdis_inner_door dw.sys matches 1 run schedule function gallery:tgate_open_inner_door 60t
