scoreboard players reset @s dw.class
give @s minecraft:iron_sword[custom_name={"fallback":"Gallery Blade","italic":false,"translate":"delve.gallery.class.wanderer.kit.0.name"},enchantments={"gallery:tide_spark":1,"minecraft:sharpness":1},custom_data={"gallery_mark":1},custom_model_data={"floats":[1]},enchantment_glint_override=false,rarity="epic",!tooltip_display,use_cooldown={"seconds":2},weapon={"disable_blocking_for_seconds":0.5d,"item_damage_per_attack":1}] 1
give @s minecraft:leather_boots 1
execute unless score #kit_wanderer_2 dw.sys matches 1 run give @s minecraft:bread 3
scoreboard players set #kit_wanderer_2 dw.sys 1
give @s minecraft:potion[custom_name={"fallback":"Curator's Draught","italic":false,"translate":"delve.gallery.class.wanderer.kit.3.name"},potion_contents={potion:"minecraft:water",custom_effects:[{id:"minecraft:night_vision",duration:200,amplifier:0}],custom_color:4159204},use_remainder={id:"minecraft:glass_bottle",count:1,components:{"minecraft:custom_data":{dw_flask_empty:1b}}}] 1
give @s minecraft:firework_rocket[fireworks={flight_duration:1b,explosions:[{shape:"large_ball",colors:[I;10543168]}]}] 2
give @s minecraft:carrot_on_a_stick 1
give @s minecraft:spyglass 1
give @s minecraft:bow 1
give @s minecraft:arrow 16
tag @s add dw_class_wanderer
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
