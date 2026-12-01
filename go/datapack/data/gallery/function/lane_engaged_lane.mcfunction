execute if entity @a[distance=..8,tag=!dw_cutscene] run return 1
execute on target run return 1
execute on attacker if entity @s[type=minecraft:player,tag=!dw_cutscene] run return 1
return 0
