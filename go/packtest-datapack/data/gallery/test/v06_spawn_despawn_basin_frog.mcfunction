#> The Gallery: spawn-actor `actor/basin-frog` appears; despawn kill & vanish both remove it
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
kill @e[tag=dw_actor_basin_frog]
function gallery:spawn_actor_basin_frog
execute store result score #sp_sdsp_basin_frog dw.sys if entity @e[tag=dw_actor_basin_frog]
assert score #sp_sdsp_basin_frog dw.sys matches 1..
kill @e[tag=dw_actor_basin_frog]
execute store result score #k_sdsp_basin_frog dw.sys if entity @e[tag=dw_actor_basin_frog]
assert score #k_sdsp_basin_frog dw.sys matches 0
function gallery:spawn_actor_basin_frog
tp @e[tag=dw_actor_basin_frog] ~ -128 ~
kill @e[tag=dw_actor_basin_frog]
execute store result score #v_sdsp_basin_frog dw.sys if entity @e[tag=dw_actor_basin_frog]
assert score #v_sdsp_basin_frog dw.sys matches 0
