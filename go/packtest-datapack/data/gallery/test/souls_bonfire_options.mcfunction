#> The Gallery: save-only saves and nothing else; rest refills the flask (spec-0016 §1)
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
tag @p add dw_bfopt
tag @a[tag=dw_bfopt,limit=1] add dw_class_wanderer
clear @a[tag=dw_bfopt,limit=1] minecraft:potion
give @a[tag=dw_bfopt,limit=1] minecraft:potion[custom_name={"fallback":"Curator's Draught","italic":false,"translate":"delve.gallery.class.wanderer.kit.3.name"},potion_contents={potion:"minecraft:water",custom_effects:[{id:"minecraft:night_vision",duration:200,amplifier:0}],custom_color:4159204},use_remainder={id:"minecraft:glass_bottle",count:1,components:{"minecraft:custom_data":{dw_flask_empty:1b}}}] 1
data modify storage dw:cp pos set value [0, 0, 0]
execute as @a[tag=dw_bfopt,limit=1] run function gallery:bonfire_pick_save_0
execute store result score #bo_save dw.sys run clear @a[tag=dw_bfopt,limit=1] minecraft:potion[potion_contents={potion:"minecraft:water",custom_effects:[{id:"minecraft:night_vision",duration:200,amplifier:0}],custom_color:4159204}] 0
assert score #bo_save dw.sys matches 1
execute store result score #bo_cp dw.sys run data get storage dw:cp pos[0]
assert score #bo_cp dw.sys matches 6
execute as @a[tag=dw_bfopt,limit=1] run function gallery:bonfire_pick_rest_0
execute store result score #bo_rest dw.sys run clear @a[tag=dw_bfopt,limit=1] minecraft:potion[potion_contents={potion:"minecraft:water",custom_effects:[{id:"minecraft:night_vision",duration:200,amplifier:0}],custom_color:4159204}] 0
assert score #bo_rest dw.sys matches 1
execute store result score #bo_any dw.sys run clear @a[tag=dw_bfopt,limit=1] minecraft:potion 0
assert score #bo_any dw.sys matches 1
clear @a[tag=dw_bfopt,limit=1] minecraft:potion
tag @a[tag=dw_bfopt,limit=1] remove dw_class_wanderer
