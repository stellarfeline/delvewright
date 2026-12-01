execute if entity @e[type=minecraft:item,nbt={Item:{components:{"minecraft:custom_data":{dw_journal:1b}}}}] run scoreboard players add #epoch dw.guide 1
kill @e[type=minecraft:item,nbt={Item:{components:{"minecraft:custom_data":{dw_journal:1b}}}}]
execute if entity @e[type=minecraft:item,nbt={Item:{components:{"minecraft:custom_data":{dw_compass:1b}}}}] run scoreboard players add #epoch dw.guide 1
kill @e[type=minecraft:item,nbt={Item:{components:{"minecraft:custom_data":{dw_compass:1b}}}}]
