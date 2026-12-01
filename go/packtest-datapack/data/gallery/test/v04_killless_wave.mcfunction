#> The Gallery: kill-less spawn-wave `wave/loft-bat` spawns its mobs
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
kill @e[tag=dw_wave_loft_bat]
function gallery:spawn_loft_bat
execute store result score #kw_klwv dw.sys if entity @e[tag=dw_wave_loft_bat]
assert score #kw_klwv dw.sys matches 1
