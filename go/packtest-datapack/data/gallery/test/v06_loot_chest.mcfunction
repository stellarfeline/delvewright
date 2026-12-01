#> The Gallery: loot `loot/pedestal-case` fills its chest on init (spec-0021)
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
setblock 16 67 27 minecraft:chest[facing=north,type=single]
scoreboard players set #placed dw.sys 1
scoreboard players set #loot_chest_0 dw.sys 0
execute store success score #loot_chest_0 dw.sys if data block 16 67 27 Items[{Slot:0b,id:"minecraft:iron_pickaxe"}]
assert score #loot_chest_0 dw.sys matches 1
scoreboard players set #loot_chest_1 dw.sys 0
execute store success score #loot_chest_1 dw.sys if data block 16 67 27 Items[{Slot:1b,id:"minecraft:emerald"}]
assert score #loot_chest_1 dw.sys matches 1
