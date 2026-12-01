#> The Gallery: activating objective `obj/scoop-the-axolotl` places its own affordance
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
execute store result score #fx0_scoop_the_axolotl_0 dw.sys if entity @e[tag=dw_pup_bay_axolotl]
function gallery:spawn_actor_bay_axolotl
execute at @e[tag=dw_pup_bay_axolotl,limit=1] unless entity @e[tag=dw_abody_bay_axolotl] run summon minecraft:interaction ~ ~ ~ {width:1.0f,height:2.0f,response:1b,Invulnerable:1b,Tags:["dw_borne","dw_actor_bay_axolotl","dw_abody_bay_axolotl","dw_trig_dw_answer_actor_bay_axolotl_struck","dw_trig_dw_answer_actor_bay_axolotl_touched"]}
execute store result score #fx1_scoop_the_axolotl dw.sys if entity @e[tag=dw_abody_bay_axolotl]
assert score #fx1_scoop_the_axolotl dw.sys matches 1
function gallery:activate_o_scoop_the_axolotl
execute store result score #fx1_scoop_the_axolotl dw.sys if entity @e[tag=dw_abody_bay_axolotl]
assert score #fx1_scoop_the_axolotl dw.sys matches 0
execute if score #fx0_scoop_the_axolotl_0 dw.sys matches 0 run kill @e[tag=dw_actor_bay_axolotl]
execute if score #fx0_scoop_the_axolotl_0 dw.sys matches 1.. at @e[tag=dw_pup_bay_axolotl,limit=1] unless entity @e[tag=dw_abody_bay_axolotl] run summon minecraft:interaction ~ ~ ~ {width:1.0f,height:2.0f,response:1b,Invulnerable:1b,Tags:["dw_borne","dw_actor_bay_axolotl","dw_abody_bay_axolotl","dw_trig_dw_answer_actor_bay_axolotl_struck","dw_trig_dw_answer_actor_bay_axolotl_touched"]}
