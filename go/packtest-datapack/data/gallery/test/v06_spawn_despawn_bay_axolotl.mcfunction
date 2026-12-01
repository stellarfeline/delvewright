#> The Gallery: spawn-actor `actor/bay-axolotl` appears; despawn kill & vanish both remove it
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
kill @e[tag=dw_actor_bay_axolotl]
function gallery:spawn_actor_bay_axolotl
execute store result score #sp_sdsp_bay_axolotl dw.sys if entity @e[tag=dw_actor_bay_axolotl]
assert score #sp_sdsp_bay_axolotl dw.sys matches 1..
kill @e[tag=dw_actor_bay_axolotl]
execute store result score #k_sdsp_bay_axolotl dw.sys if entity @e[tag=dw_actor_bay_axolotl]
assert score #k_sdsp_bay_axolotl dw.sys matches 0
function gallery:spawn_actor_bay_axolotl
tp @e[tag=dw_actor_bay_axolotl] ~ -128 ~
kill @e[tag=dw_actor_bay_axolotl]
execute store result score #v_sdsp_bay_axolotl dw.sys if entity @e[tag=dw_actor_bay_axolotl]
assert score #v_sdsp_bay_axolotl dw.sys matches 0
