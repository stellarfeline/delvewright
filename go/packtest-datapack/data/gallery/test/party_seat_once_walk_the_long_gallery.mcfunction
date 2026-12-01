#> The Gallery: completing `obj/walk-the-long-gallery` with 3 players present seats `wave/loft-bat` once, at the count declared for 3 players
# @environment gallery:solo/party_seat_once_walk_the_long_gallery
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
tag @p add dw_t_psop_walk_the_long_gallery
dummy dwso0p1 spawn
tag @a[name=dwso0p1,limit=1] add dw_t_psop_walk_the_long_gallery
dummy dwso0p2 spawn
tag @a[name=dwso0p2,limit=1] add dw_t_psop_walk_the_long_gallery
tag @e[tag=dw_wave_loft_bat] add dw_t_pso_walk_the_long_gallery
scoreboard players set #party dw.o_walk_the_long_gallery 0
tag @a[tag=!dw_t_psop_walk_the_long_gallery,tag=!dw_cutscene] add dw_t_psox_walk_the_long_gallery
tag @a[tag=dw_t_psox_walk_the_long_gallery] add dw_cutscene
execute as @a[tag=dw_t_psop_walk_the_long_gallery] run function gallery:complete_o_walk_the_long_gallery
tag @a[tag=dw_t_psox_walk_the_long_gallery] remove dw_cutscene
tag @a[tag=dw_t_psox_walk_the_long_gallery] remove dw_t_psox_walk_the_long_gallery
execute store result score #pso_walk_the_long_gallery_0 dw.sys if entity @e[tag=dw_wave_loft_bat,tag=!dw_t_pso_walk_the_long_gallery]
assert score #pso_walk_the_long_gallery_0 dw.sys matches 1
kill @e[tag=dw_wave_loft_bat,tag=!dw_t_pso_walk_the_long_gallery]
tag @e[tag=dw_t_pso_walk_the_long_gallery] remove dw_t_pso_walk_the_long_gallery
tag @a[tag=dw_t_psop_walk_the_long_gallery] remove dw_t_psop_walk_the_long_gallery
dummy dwso0p1 leave
dummy dwso0p2 leave
