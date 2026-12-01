#> The Gallery: the `minecraft:armor_stand` `sword_stand` is summoned and filled as the engine owns it (spec-0111)
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
function gallery:holder_sword_stand
scoreboard players set #hn_sword_stand dw.sys 0
execute store result score #hn_sword_stand dw.sys if entity @e[tag=dw_holder_sword_stand]
assert score #hn_sword_stand dw.sys matches 1
scoreboard players set #hs0_sword_stand dw.sys 0
execute store success score #hs0_sword_stand dw.sys if items entity @e[tag=dw_holder_sword_stand,limit=1] armor.head minecraft:iron_helmet
assert score #hs0_sword_stand dw.sys matches 1
scoreboard players set #hs1_sword_stand dw.sys 0
execute store success score #hs1_sword_stand dw.sys if items entity @e[tag=dw_holder_sword_stand,limit=1] weapon.mainhand minecraft:iron_sword
assert score #hs1_sword_stand dw.sys matches 1
scoreboard players set #hf0_sword_stand dw.sys 0
execute store success score #hf0_sword_stand dw.sys if entity @e[tag=dw_holder_sword_stand,nbt={Invulnerable:1b}]
assert score #hf0_sword_stand dw.sys matches 1
scoreboard players set #hf1_sword_stand dw.sys 0
execute store success score #hf1_sword_stand dw.sys if entity @e[tag=dw_holder_sword_stand,nbt={DisabledSlots:4140544}]
assert score #hf1_sword_stand dw.sys matches 1
scoreboard players set #hf2_sword_stand dw.sys 0
execute store success score #hf2_sword_stand dw.sys unless entity @e[tag=dw_holder_sword_stand,nbt={Marker:1b}]
assert score #hf2_sword_stand dw.sys matches 1
scoreboard players set #hf3_sword_stand dw.sys 0
execute store success score #hf3_sword_stand dw.sys if entity @e[tag=dw_holder_sword_stand,nbt={ShowArms:1b}]
assert score #hf3_sword_stand dw.sys matches 1
