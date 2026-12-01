#> The Gallery: loot `loot/gallery-end-stores` fills its brewing_stand on init (spec-0021)
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
setblock 28 74 5 minecraft:brewing_stand[has_bottle_0=false,has_bottle_1=false,has_bottle_2=false]
scoreboard players set #placed dw.sys 1
scoreboard players set #loot_brewing_stand_0 dw.sys 0
execute store success score #loot_brewing_stand_0 dw.sys if data block 28 74 5 Items[{Slot:0b,id:"minecraft:glass_bottle"}]
assert score #loot_brewing_stand_0 dw.sys matches 1
scoreboard players set #loot_brewing_stand_1 dw.sys 0
execute store success score #loot_brewing_stand_1 dw.sys if data block 28 74 5 Items[{Slot:0b,id:"minecraft:glass_bottle"}]
assert score #loot_brewing_stand_1 dw.sys matches 1
