#> The Gallery: activating objective `obj/row-the-basin` places its own affordance
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
function gallery:activate_o_row_the_basin
execute store result score #fx1_row_the_basin dw.sys if entity @e[tag=dw_i_row_the_basin]
assert score #fx1_row_the_basin dw.sys matches 0
execute unless entity @e[tag=dw_i_row_the_basin] run summon minecraft:interaction 521.8125 65.24 150.5 {width:0.395f,height:0.52f,response:1b,Invulnerable:1b,Tags:["dw_fixture","dw_i_row_the_basin","dw_trig_dw_answer_obj_row_the_basin_not_yet","dw_trig_dw_answer_obj_row_the_basin_done"]}
