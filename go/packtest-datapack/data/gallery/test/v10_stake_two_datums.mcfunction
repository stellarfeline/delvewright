#> The Gallery: one death's two forfeits leave ONE place, and one press gives both back (spec-0032). Two coincident `minecraft:interaction` boxes would be the ray-pick tie `DW0878` refuses for authored affordances. NOT a death test — a PackTest fake player cannot die; the death edge is the bot tier's (AC9).
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
tag @p add dw_stkpair
execute at @a[tag=dw_stkpair,limit=1] run kill @e[tag=dw_stk,distance=..1]
execute at @a[tag=dw_stkpair,limit=1] run kill @e[tag=dw_stk_display,distance=..1]
scoreboard players set @a[tag=dw_stkpair,limit=1] dw.kl0_tokens 0
scoreboard players set @a[tag=dw_stkpair,limit=1] dw.kv0_tokens 0
scoreboard players set @a[tag=dw_stkpair,limit=1] dw.kl1_tokens 0
scoreboard players set @a[tag=dw_stkpair,limit=1] dw.kv1_tokens 0
scoreboard players set @a[tag=dw_stkpair,limit=1] dw.kl0_relics 0
scoreboard players set @a[tag=dw_stkpair,limit=1] dw.kv0_relics 0
scoreboard players set @a[tag=dw_stkpair,limit=1] dw.s_tokens 40
scoreboard players set @a[tag=dw_stkpair,limit=1] dw.s_relics 40
execute as @a[tag=dw_stkpair,limit=1] at @a[tag=dw_stkpair,limit=1] run function gallery:stk_drop_tokens
execute as @a[tag=dw_stkpair,limit=1] at @a[tag=dw_stkpair,limit=1] run function gallery:stk_drop_relics
execute at @a[tag=dw_stkpair,limit=1] store result score #stkpair_boxes dw.sys if entity @e[tag=dw_stk,distance=..1]
assert score #stkpair_boxes dw.sys matches 1
execute at @a[tag=dw_stkpair,limit=1] store result score #stkpair_hw dw.sys if entity @e[tag=dw_stk_display,distance=..1]
assert score #stkpair_hw dw.sys matches 1
execute store result score #stkpair_lost_a dw.sys run scoreboard players get @a[tag=dw_stkpair,limit=1] dw.s_tokens
assert score #stkpair_lost_a dw.sys matches ..39
execute store result score #stkpair_lost_b dw.sys run scoreboard players get @a[tag=dw_stkpair,limit=1] dw.s_relics
assert score #stkpair_lost_b dw.sys matches ..39
execute at @a[tag=dw_stkpair,limit=1] run dummy @a[tag=dw_stkpair,limit=1] use entity @e[tag=dw_stk,distance=..1,limit=1,sort=nearest]
execute as @a[tag=dw_stkpair,limit=1] run function gallery:stk_collect
execute store result score #stkpair_back_a dw.sys run scoreboard players get @a[tag=dw_stkpair,limit=1] dw.s_tokens
assert score #stkpair_back_a dw.sys matches 40
execute store result score #stkpair_back_b dw.sys run scoreboard players get @a[tag=dw_stkpair,limit=1] dw.s_relics
assert score #stkpair_back_b dw.sys matches 40
execute at @a[tag=dw_stkpair,limit=1] as @e[tag=dw_stk,distance=..1] at @s run function gallery:stk_gc
execute at @a[tag=dw_stkpair,limit=1] store result score #stkpair_gone dw.sys if entity @e[tag=dw_stk,distance=..1]
assert score #stkpair_gone dw.sys matches 0
execute at @a[tag=dw_stkpair,limit=1] store result score #stkpair_hwgone dw.sys if entity @e[tag=dw_stk_display,distance=..1]
assert score #stkpair_hwgone dw.sys matches 0
