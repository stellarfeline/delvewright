#> The Gallery: move-actor walks its puppet to the destination cell
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
kill @e[tag=dw_actor_standard_bearer]
function gallery:spawn_actor_standard_bearer
scoreboard players set #at_standard_bearer_vantage_o2_0_0_be838ec426d9fc27b dw.sys 17
function gallery:ma_tick_standard_bearer_vantage_o2_0_0_be838ec426d9fc27b
execute store result score #arr_mvac dw.sys if entity @e[tag=dw_pup_standard_bearer,x=17,dx=0,y=67,dy=0,z=27,dz=0]
assert score #arr_mvac dw.sys matches 1..
kill @e[tag=dw_actor_standard_bearer]
