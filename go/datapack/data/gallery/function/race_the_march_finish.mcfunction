tag @s remove dw_rcg_the_march
execute unless score #r1st_the_march dw.sys matches 1 run schedule function gallery:race_the_march_end 100t replace
scoreboard players set #r1st_the_march dw.sys 1
execute unless entity @a[tag=dw_rcg_the_march] unless entity @e[tag=dw_actor_standard_bearer,type=!minecraft:interaction,tag=dw_rcg_the_march] run function gallery:race_the_march_end
