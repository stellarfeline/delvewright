#> The Gallery: loot `loot/ferryman-stores` fills its barrel when its beat runs it (spec-0134)
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
setblock 2 67 29 minecraft:barrel
scoreboard players set #placed dw.sys 1
function gallery:fill_ferryman_stores
scoreboard players set #loot_barrel_0 dw.sys 0
execute store success score #loot_barrel_0 dw.sys if data block 2 67 29 Items[{Slot:0b,id:"minecraft:bread"}]
assert score #loot_barrel_0 dw.sys matches 1
scoreboard players set #loot_barrel_1 dw.sys 0
execute store success score #loot_barrel_1 dw.sys if data block 2 67 29 Items[{Slot:2b,id:"minecraft:potion"}]
assert score #loot_barrel_1 dw.sys matches 1
