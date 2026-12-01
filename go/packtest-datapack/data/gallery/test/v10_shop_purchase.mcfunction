#> The Gallery: a purchase debits the purse, and one that cannot be afforded is refused (spec-0032)
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
tag @p add dw_shoptest
execute as @a[tag=dw_shoptest,limit=1] run scoreboard players set #party dw.f_hall_sealed 0
execute as @a[tag=dw_shoptest,limit=1] run scoreboard players set @s dw.s_tokens 4
scoreboard players set @a[tag=dw_shoptest,limit=1] dw.s_tokens 100
execute as @a[tag=dw_shoptest,limit=1] run function gallery:shop_pick_0_0
execute store result score #sh_paid dw.sys run scoreboard players get @a[tag=dw_shoptest,limit=1] dw.s_tokens
assert score #sh_paid dw.sys matches ..99
scoreboard players set @a[tag=dw_shoptest,limit=1] dw.s_tokens 0
execute as @a[tag=dw_shoptest,limit=1] run function gallery:shop_pick_0_0
execute store result score #sh_broke dw.sys run scoreboard players get @a[tag=dw_shoptest,limit=1] dw.s_tokens
assert score #sh_broke dw.sys matches 0
