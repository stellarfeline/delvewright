#> The Gallery: spawn-actor `actor/hall-page` appears; despawn kill & vanish both remove it
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
kill @e[tag=dw_actor_hall_page]
function gallery:spawn_actor_hall_page
execute store result score #sp_sdsp_hall_page dw.sys if entity @e[tag=dw_actor_hall_page]
assert score #sp_sdsp_hall_page dw.sys matches 1..
kill @e[tag=dw_actor_hall_page]
execute store result score #k_sdsp_hall_page dw.sys if entity @e[tag=dw_actor_hall_page]
assert score #k_sdsp_hall_page dw.sys matches 0
function gallery:spawn_actor_hall_page
tp @e[tag=dw_actor_hall_page] ~ -128 ~
kill @e[tag=dw_actor_hall_page]
execute store result score #v_sdsp_hall_page dw.sys if entity @e[tag=dw_actor_hall_page]
assert score #v_sdsp_hall_page dw.sys matches 0
