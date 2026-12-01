#> The Gallery: actor `actor/bay-axolotl`'s answer box stands with its puppet and is gone when the twin stands
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
kill @e[tag=dw_actor_bay_axolotl]
scoreboard players set #act_scoop_the_axolotl dw.sys 0
function gallery:spawn_actor_bay_axolotl
execute store result score #abx_sp_bay_axolotl dw.sys if entity @e[type=minecraft:interaction,tag=dw_abody_bay_axolotl]
assert score #abx_sp_bay_axolotl dw.sys matches 1
scoreboard players set #act_scoop_the_axolotl dw.sys 0
function gallery:spawn_actor_bay_axolotl
execute store result score #abx_sp2_bay_axolotl dw.sys if entity @e[type=minecraft:interaction,tag=dw_abody_bay_axolotl]
assert score #abx_sp2_bay_axolotl dw.sys matches 1
function gallery:unleash_bay_axolotl
execute store result score #abx_un_bay_axolotl dw.sys if entity @e[tag=dw_abody_bay_axolotl]
assert score #abx_un_bay_axolotl dw.sys matches 0
execute store result score #abx_tw_bay_axolotl dw.sys if entity @e[type=minecraft:axolotl,tag=dw_actor_bay_axolotl]
assert score #abx_tw_bay_axolotl dw.sys matches 1
kill @e[tag=dw_actor_bay_axolotl]
