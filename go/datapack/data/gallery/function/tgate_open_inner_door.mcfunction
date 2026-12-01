fill 19 67 15 20 69 15 minecraft:air replace minecraft:iron_bars
execute unless score #tgdis_inner_door dw.sys matches 1 run schedule function gallery:tgate_close_inner_door 40t
