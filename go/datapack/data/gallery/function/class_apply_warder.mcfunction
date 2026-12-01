scoreboard players reset @s dw.class
give @s minecraft:shield[custom_name={"fallback":"Hall Guard's Shield","italic":false,"translate":"delve.gallery.class.warder.kit.0.name"}] 1
give @s minecraft:stone_axe 1
give @s minecraft:potion[custom_name={"fallback":"Warder's Flask","italic":false,"translate":"delve.gallery.class.warder.kit.2.name"},potion_contents={potion:"minecraft:healing"},use_remainder={id:"minecraft:glass_bottle",count:1,components:{"minecraft:custom_data":{dw_flask_empty:1b}}}] 2
give @s minecraft:carrot_on_a_stick 1
give @s minecraft:bow 1
give @s minecraft:arrow 16
give @s minecraft:iron_sword[enchantments={"gallery:tide_spark":1}] 1
tag @s add dw_class_warder
scoreboard players set @s dw.classed 1
scoreboard players set #party dw.qa_near_hall 1
function gallery:compass_give
function gallery:journal_give
function gallery:guide_refresh
teleport @s 15 67 2
execute if score #cp dw.sys matches 0 run function gallery:cp_seat_0
execute if score #cp dw.sys matches 1 run function gallery:cp_seat_1
execute if score #cp dw.sys matches 2 run function gallery:cp_seat_2
execute if score #cp dw.sys matches 3 run function gallery:cp_seat_3
execute if score #cp dw.sys matches 4 run function gallery:cp_seat_4
execute if score #cp dw.sys matches 5 run function gallery:cp_seat_5
execute if score #cp dw.sys matches 6 run function gallery:cp_seat_6
tellraw @s {"fallback":"The long hall was emptied long ago, and the chest in its end room holds nothing. What this hall keeps, it keeps for you.","translate":"delve.gallery.containers.decoration_notice"}
execute as @s at @s run playsound minecraft:block.chest.close player @s
