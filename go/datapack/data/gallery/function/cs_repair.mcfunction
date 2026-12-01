gamemode adventure @s
tag @s remove dw_cutscene
execute unless score @s dw.cs_saved matches 1 run data modify storage dw:cs at.x set from storage dw:cp pos[0]
execute unless score @s dw.cs_saved matches 1 run data modify storage dw:cs at.y set from storage dw:cp pos[1]
execute unless score @s dw.cs_saved matches 1 run data modify storage dw:cs at.z set from storage dw:cp pos[2]
execute unless score @s dw.cs_saved matches 1 run function gallery:cs_repair_tp with storage dw:cs at
execute if score @s dw.cs_saved matches 1 run function gallery:cs_return
