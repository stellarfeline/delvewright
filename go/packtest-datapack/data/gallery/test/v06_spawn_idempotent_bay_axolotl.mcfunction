#> The Gallery: spawn-actor `actor/bay-axolotl` is idempotent (one puppet, not two)
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
kill @e[tag=dw_actor_bay_axolotl]
function gallery:spawn_actor_bay_axolotl
function gallery:spawn_actor_bay_axolotl
execute store result score #n_sidm_bay_axolotl dw.sys if entity @e[tag=dw_pup_bay_axolotl]
assert score #n_sidm_bay_axolotl dw.sys matches 1
kill @e[tag=dw_actor_bay_axolotl]
