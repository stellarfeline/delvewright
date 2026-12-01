scoreboard players set #hlin_p_shop_0 dw.guide 0
execute if entity @a[x=27,y=67,z=8,dx=2,dy=0,dz=2,tag=!dw_cutscene] run scoreboard players set #hlin_p_shop_0 dw.guide 1
execute if entity @a[x=28,y=67,z=7,dx=1,dy=0,dz=0,tag=!dw_cutscene] run scoreboard players set #hlin_p_shop_0 dw.guide 1
execute if entity @a[x=28,y=67,z=11,dx=1,dy=0,dz=0,tag=!dw_cutscene] run scoreboard players set #hlin_p_shop_0 dw.guide 1
execute if entity @a[x=28,y=67,z=12,dx=0,dy=0,dz=0,tag=!dw_cutscene] run scoreboard players set #hlin_p_shop_0 dw.guide 1
execute if score #hlin_p_shop_0 dw.guide matches 1 unless score #hl_p_shop_0 dw.guide matches 1 run function gallery:hl_on_p_shop_0
execute if score #hlin_p_shop_0 dw.guide matches 0 if score #hl_p_shop_0 dw.guide matches 1 run function gallery:hl_off_p_shop_0
execute if score #hl_p_shop_0 dw.guide matches 1 run function gallery:hl_hold_p_shop_0
