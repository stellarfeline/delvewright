#> The Gallery: one click box at [7, 67, 9] carries 2 press(es), and each click reaches its own
# @environment gallery:solo/shared_box_7_67_9
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
kill @e[type=minecraft:interaction,tag=dw_trig_strike_the_hearth]
kill @e[type=minecraft:interaction,tag=dw_trig_warm_at_the_hearth]
kill @e[type=minecraft:interaction,tag=dw_trig_dw_answer_trig_strike_the_hearth_not_yet]
kill @e[type=minecraft:interaction,tag=dw_trig_dw_answer_trig_strike_the_hearth_done]
summon minecraft:interaction 7.5 66.99 9.5 {width:1.02f,height:0.52f,response:1b,Invulnerable:1b,Tags:["dw_fixture","dw_trig_strike_the_hearth","dw_trig_warm_at_the_hearth","dw_trig_dw_answer_trig_strike_the_hearth_not_yet","dw_trig_dw_answer_trig_strike_the_hearth_done"]}
execute store result score #sbx_7_67_9 dw.sys if entity @e[type=minecraft:interaction,tag=dw_trig_strike_the_hearth,tag=dw_trig_warm_at_the_hearth,tag=dw_trig_dw_answer_trig_strike_the_hearth_not_yet,tag=dw_trig_dw_answer_trig_strike_the_hearth_done]
assert score #sbx_7_67_9 dw.sys matches 1
execute store result score #sbx_7_67_9 dw.sys if entity @e[type=minecraft:interaction,tag=dw_trig_strike_the_hearth]
assert score #sbx_7_67_9 dw.sys matches 1
execute store result score #sbx_7_67_9 dw.sys if entity @e[type=minecraft:interaction,tag=dw_trig_warm_at_the_hearth]
assert score #sbx_7_67_9 dw.sys matches 1
execute store result score #sbx_7_67_9 dw.sys if entity @e[type=minecraft:interaction,tag=dw_trig_dw_answer_trig_strike_the_hearth_not_yet]
assert score #sbx_7_67_9 dw.sys matches 1
execute store result score #sbx_7_67_9 dw.sys if entity @e[type=minecraft:interaction,tag=dw_trig_dw_answer_trig_strike_the_hearth_done]
assert score #sbx_7_67_9 dw.sys matches 1
scoreboard players set #trig_strike_the_hearth dw.sys 0
scoreboard players set #trig_warm_at_the_hearth dw.sys 0
data modify entity @e[type=minecraft:interaction,tag=dw_trig_strike_the_hearth,limit=1] attack set value {player:[I;0,0,0,1],timestamp:1L}
execute if entity @e[tag=dw_trig_warm_at_the_hearth,nbt={interaction:{}}] run function gallery:trig_warm_at_the_hearth
execute as @e[tag=dw_trig_warm_at_the_hearth] run data remove entity @s interaction
execute as @e[type=minecraft:interaction,tag=dw_trig_strike_the_hearth,limit=1] run data remove entity @s attack
assert score #trig_warm_at_the_hearth dw.sys matches 0
scoreboard players set #trig_strike_the_hearth dw.sys 0
scoreboard players set #trig_warm_at_the_hearth dw.sys 0
data modify entity @e[type=minecraft:interaction,tag=dw_trig_strike_the_hearth,limit=1] interaction set value {player:[I;0,0,0,1],timestamp:1L}
execute if entity @e[tag=dw_trig_warm_at_the_hearth,nbt={interaction:{}}] run function gallery:trig_warm_at_the_hearth
execute as @e[tag=dw_trig_warm_at_the_hearth] run data remove entity @s interaction
execute as @e[type=minecraft:interaction,tag=dw_trig_strike_the_hearth,limit=1] run data remove entity @s interaction
assert score #trig_warm_at_the_hearth dw.sys matches 1
