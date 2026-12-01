#> The Gallery: a rest mends every carried item in place and takes back only the flask's empties (spec-0016 §1)
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
tag @s add dw_class_wanderer
clear @s
item replace entity @s weapon.offhand with minecraft:shield[damage=300]
item replace entity @s armor.chest with minecraft:iron_chestplate[damage=100]
item replace entity @s container.1 with minecraft:iron_sword[damage=200]
item replace entity @s container.35 with minecraft:bow[damage=50]
item replace entity @s container.2 with minecraft:iron_sword
item replace entity @s container.3 with minecraft:bread 7
item replace entity @s container.4 with minecraft:glass_bottle 5
item replace entity @s container.5 with minecraft:potion[custom_name={"fallback":"Curator's Draught","italic":false,"translate":"delve.gallery.class.wanderer.kit.3.name"},potion_contents={potion:"minecraft:water",custom_effects:[{id:"minecraft:night_vision",duration:200,amplifier:0}],custom_color:4159204},use_remainder={id:"minecraft:glass_bottle",count:1,components:{"minecraft:custom_data":{dw_flask_empty:1b}}}]
execute store result score #mark_bfmd dw.sys if items entity @s container.5 minecraft:potion[use_remainder={id:"minecraft:glass_bottle",count:1,components:{"minecraft:custom_data":{dw_flask_empty:1b}}}]
assert score #mark_bfmd dw.sys matches 1
item replace entity @s container.6 with minecraft:glass_bottle[custom_data={dw_flask_empty:1b}] 2
function gallery:bonfire_pick_rest_0
scoreboard players set #mend_bfmd dw.sys 0
execute if items entity @s weapon.offhand minecraft:shield[damage=0] run scoreboard players add #mend_bfmd dw.sys 1
execute if items entity @s armor.chest minecraft:iron_chestplate[damage=0] run scoreboard players add #mend_bfmd dw.sys 1
execute if items entity @s container.1 minecraft:iron_sword[damage=0] run scoreboard players add #mend_bfmd dw.sys 1
execute if items entity @s container.35 minecraft:bow[damage=0] run scoreboard players add #mend_bfmd dw.sys 1
assert score #mend_bfmd dw.sys matches 4
scoreboard players set #keep_bfmd dw.sys 0
execute if items entity @s container.2 minecraft:iron_sword[damage=0] run scoreboard players add #keep_bfmd dw.sys 1
execute if items entity @s container.3 minecraft:bread run scoreboard players add #keep_bfmd dw.sys 1
assert score #keep_bfmd dw.sys matches 2
execute store result score #bread_bfmd dw.sys run clear @s minecraft:bread 0
assert score #bread_bfmd dw.sys matches 7
execute store result score #sword_bfmd dw.sys run clear @s minecraft:iron_sword 0
assert score #sword_bfmd dw.sys matches 2
execute store result score #mine_bfmd dw.sys run clear @s minecraft:glass_bottle[custom_data={dw_flask_empty:1b}] 0
assert score #mine_bfmd dw.sys matches 0
execute store result score #glass_bfmd dw.sys run clear @s minecraft:glass_bottle 0
assert score #glass_bfmd dw.sys matches 5
execute store result score #flask_bfmd dw.sys run clear @s minecraft:potion[potion_contents={potion:"minecraft:water",custom_effects:[{id:"minecraft:night_vision",duration:200,amplifier:0}],custom_color:4159204}] 0
assert score #flask_bfmd dw.sys matches 1
clear @s
tag @s remove dw_class_wanderer
