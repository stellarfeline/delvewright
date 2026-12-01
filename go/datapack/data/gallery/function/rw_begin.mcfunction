scoreboard players operation #rw_others dw.sys = #alive dw.sys
scoreboard players remove #rw_others dw.sys 1
execute if score #present dw.sys matches 2.. if entity @s[tag=!dw_wiped] if score #rw_others dw.sys matches 1.. run return run function gallery:rw_start
function gallery:cp_respawn_fire
