scoreboard players reset @s dw.shop
execute unless score #party dw.f_hall_sealed matches 1 if score @s dw.s_tokens matches ..3 run tellraw @s {"fallback":"The Factor turns the key over once and puts it back. Four tokens, he says.","translate":"delve.gallery.fx.shop.counter.0.0.narrate"}
execute unless score #party dw.f_hall_sealed matches 1 if score #party dw.s_labels_read matches ..9 if score @s dw.s_tokens matches 4.. run give @s minecraft:iron_pickaxe 1
execute unless score #party dw.f_hall_sealed matches 1 if score @s dw.s_tokens matches 4.. run scoreboard players remove @s dw.s_tokens 4
function gallery:count/mark
execute as @a at @s run function gallery:count/cheer
execute as @e[tag=dw_actor_hall_usher] at @s run function gallery:count/bow
