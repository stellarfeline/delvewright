#> The Gallery: spawn-actor `actor/standard-bearer` appears; despawn kill & vanish both remove it
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
kill @e[tag=dw_actor_standard_bearer]
function gallery:spawn_actor_standard_bearer
execute store result score #sp_sdsp_standard_bearer dw.sys if entity @e[tag=dw_actor_standard_bearer]
assert score #sp_sdsp_standard_bearer dw.sys matches 1..
kill @e[tag=dw_actor_standard_bearer]
execute store result score #k_sdsp_standard_bearer dw.sys if entity @e[tag=dw_actor_standard_bearer]
assert score #k_sdsp_standard_bearer dw.sys matches 0
function gallery:spawn_actor_standard_bearer
tp @e[tag=dw_actor_standard_bearer] ~ -128 ~
kill @e[tag=dw_actor_standard_bearer]
execute store result score #v_sdsp_standard_bearer dw.sys if entity @e[tag=dw_actor_standard_bearer]
assert score #v_sdsp_standard_bearer dw.sys matches 0
