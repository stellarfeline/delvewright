#> The Gallery: activating objective `obj/lift-the-lid` places its own affordance
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
function gallery:activate_o_lift_the_lid
execute store result score #fx1_lift_the_lid dw.sys if entity @e[tag=dw_i_lift_the_lid]
assert score #fx1_lift_the_lid dw.sys matches 0
execute unless entity @e[tag=dw_i_lift_the_lid] run summon minecraft:interaction 29.5 66.99 22.5 {width:0.895f,height:0.895f,response:1b,Invulnerable:1b,Tags:["dw_fixture","dw_i_lift_the_lid","dw_trig_dw_answer_obj_lift_the_lid_not_yet","dw_trig_dw_answer_obj_lift_the_lid_done"]}
