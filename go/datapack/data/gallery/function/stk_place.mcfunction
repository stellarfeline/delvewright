execute unless entity @e[tag=dw_stk,distance=..1] run summon minecraft:interaction ~ ~ ~ {width:1.0f,height:2.0f,response:1b,Invulnerable:1b,Tags:["dw_fixture","dw_stk"]}
execute unless entity @e[tag=dw_stk_display,distance=..1] run summon minecraft:item_display ~ ~ ~ {Tags:["dw_fixture","dw_stk_display"],billboard:"center",item:{id:"minecraft:soul_lantern",count:1}}
