# Each body the count reaches bows in a spark of light; one of the hall's folk is counted.
particle minecraft:happy_villager ~ ~2 ~ 0.3 0.3 0.3 0 6
execute if entity @s[type=#gallery:count/hall_folk] run scoreboard players add #folk gallery.count 1
