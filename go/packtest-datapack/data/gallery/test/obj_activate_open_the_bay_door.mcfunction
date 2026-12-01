#> The Gallery: activating objective `obj/open-the-bay-door` places its own affordance
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
function gallery:activate_o_open_the_bay_door
execute store result score #fx1_open_the_bay_door dw.sys if entity @e[tag=dw_i_open_the_bay_door]
assert score #fx1_open_the_bay_door dw.sys matches 0
execute unless entity @e[tag=dw_i_open_the_bay_door] run summon minecraft:interaction 27.5 66.99 26.5 {width:1.02f,height:2.02f,response:1b,Invulnerable:1b,Tags:["dw_fixture","dw_i_open_the_bay_door","dw_trig_dw_answer_obj_open_the_bay_door_not_yet"]}
