#> The Gallery: a stake takes the declared share and gives back exactly what it took (spec-0032). NOT a death test — a PackTest fake player cannot die; the death edge is the bot tier's (AC9).
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
tag @p add dw_stktest_tokens
execute at @a[tag=dw_stktest_tokens,limit=1] run kill @e[tag=dw_stk,distance=..1]
execute at @a[tag=dw_stktest_tokens,limit=1] run kill @e[tag=dw_stk_display,distance=..1]
scoreboard players set @a[tag=dw_stktest_tokens,limit=1] dw.kl0_tokens 0
scoreboard players set @a[tag=dw_stktest_tokens,limit=1] dw.kv0_tokens 0
scoreboard players set @a[tag=dw_stktest_tokens,limit=1] dw.kl1_tokens 0
scoreboard players set @a[tag=dw_stktest_tokens,limit=1] dw.kv1_tokens 0
scoreboard players set @a[tag=dw_stktest_tokens,limit=1] dw.s_tokens 40
execute as @a[tag=dw_stktest_tokens,limit=1] run function gallery:stk_drop_tokens
execute store result score #stk_lost_tokens dw.sys run scoreboard players get @a[tag=dw_stktest_tokens,limit=1] dw.s_tokens
assert score #stk_lost_tokens dw.sys matches 20
execute at @a[tag=dw_stktest_tokens,limit=1] store result score #stk_mark_tokens dw.sys if entity @e[tag=dw_stk,distance=..1]
assert score #stk_mark_tokens dw.sys matches 1
execute at @a[tag=dw_stktest_tokens,limit=1] run dummy @a[tag=dw_stktest_tokens,limit=1] use entity @e[tag=dw_stk,distance=..1,limit=1,sort=nearest]
execute as @a[tag=dw_stktest_tokens,limit=1] run function gallery:stk_collect
execute store result score #stk_back_tokens dw.sys run scoreboard players get @a[tag=dw_stktest_tokens,limit=1] dw.s_tokens
assert score #stk_back_tokens dw.sys matches 40
execute at @a[tag=dw_stktest_tokens,limit=1] run dummy @a[tag=dw_stktest_tokens,limit=1] use entity @e[tag=dw_stk,distance=..1,limit=1,sort=nearest]
execute as @a[tag=dw_stktest_tokens,limit=1] run function gallery:stk_collect
execute store result score #stk_twice_tokens dw.sys run scoreboard players get @a[tag=dw_stktest_tokens,limit=1] dw.s_tokens
assert score #stk_twice_tokens dw.sys matches 40
