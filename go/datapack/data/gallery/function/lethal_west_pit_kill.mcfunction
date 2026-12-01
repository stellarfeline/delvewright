damage @s 1000 minecraft:fall
scoreboard players set #leth_hp dw.sys 1
execute store result score #leth_hp dw.sys run data get entity @s Health 100
execute if score #leth_hp dw.sys matches ..0 run tellraw @s {"fallback":"The well in the terrace floor has no bottom you would survive.","translate":"delve.gallery.lethal.west-pit.message"}
