#> The Gallery: shop `shop/counter` offer 2 hands over its stacks with their enchantments
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
tag @p add dw_t_ench_0_2
clear @a[tag=dw_t_ench_0_2,limit=1]
execute as @a[tag=dw_t_ench_0_2,limit=1] run scoreboard players set #party dw.f_hall_sealed 0
execute as @a[tag=dw_t_ench_0_2,limit=1] run scoreboard players set #party dw.s_labels_read 9
execute as @a[tag=dw_t_ench_0_2,limit=1] run scoreboard players set #party dw.f_hall_sealed 0
execute as @a[tag=dw_t_ench_0_2,limit=1] run scoreboard players set #party dw.s_labels_read 9
scoreboard players set #ench_0_2_0 dw.sys 0
execute as @a[tag=dw_t_ench_0_2,limit=1] if items entity @s container.* minecraft:iron_sword[minecraft:enchantments={"minecraft:sharpness":2}] run scoreboard players set #ench_0_2_0 dw.sys 1
assert score #ench_0_2_0 dw.sys matches 0
scoreboard players set #ench_0_2_1 dw.sys 0
execute as @a[tag=dw_t_ench_0_2,limit=1] if items entity @s container.* minecraft:enchanted_book[minecraft:stored_enchantments={"minecraft:mending":1}] run scoreboard players set #ench_0_2_1 dw.sys 1
assert score #ench_0_2_1 dw.sys matches 0
execute as @a[tag=dw_t_ench_0_2,limit=1] run function gallery:shop_pick_0_2
execute as @a[tag=dw_t_ench_0_2,limit=1] if items entity @s container.* minecraft:iron_sword[minecraft:enchantments={"minecraft:sharpness":2}] run scoreboard players set #ench_0_2_0 dw.sys 1
assert score #ench_0_2_0 dw.sys matches 1
execute as @a[tag=dw_t_ench_0_2,limit=1] if items entity @s container.* minecraft:enchanted_book[minecraft:stored_enchantments={"minecraft:mending":1}] run scoreboard players set #ench_0_2_1 dw.sys 1
assert score #ench_0_2_1 dw.sys matches 1
