execute as @e[tag=dw_stk_display] at @s if entity @a[distance=..4,tag=!dw_cutscene] run data merge entity @s {Glowing:1b,glow_color_override:16755200}
execute as @e[tag=dw_stk_display] at @s unless entity @a[distance=..4,tag=!dw_cutscene] run data merge entity @s {Glowing:0b}
