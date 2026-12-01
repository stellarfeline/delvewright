scoreboard players reset @s dw.shop
execute unless score #party dw.f_hall_sealed matches 1 if score #party dw.s_labels_read matches ..9 run give @s minecraft:iron_sword[enchantments={"minecraft:sharpness":2}] 1
execute unless score #party dw.f_hall_sealed matches 1 if score #party dw.s_labels_read matches ..9 run give @s minecraft:enchanted_book[stored_enchantments={"minecraft:mending":1}] 1
