execute as @a[x=8,dx=0,y=67,dy=0,z=5,dz=0,tag=!dw_cutscene] run function gallery:lethal_lid_pit_kill
execute as @e[x=8,dx=0,y=67,dy=0,z=5,dz=0,tag=!dw_fixture,type=!minecraft:player,type=!minecraft:interaction,type=!minecraft:marker,type=!minecraft:item_display,type=!minecraft:block_display,type=!minecraft:text_display] run damage @s 1000 minecraft:fall
