# One turn of the count: who stands in the hall, whether the Curator is there, whether the pedestal is clear.
scoreboard players add #rounds gallery.count 1
execute store result score #in_hall gallery.count if entity @a[{{within:area/hall}}]
execute if entity {{body:npc/curator}} run scoreboard players add #curator gallery.count 1
execute if block {{pos:anchor/pedestal}} #{{own:count/open_air}} run scoreboard players add #clear gallery.count 1
execute store success score #unchanged gallery.count if blocks {{box:area/hall}} {{pos:anchor/pedestal}} all
# The story's own variables, read by name: a flag reads 1 once set; a datum reads its value; a condition reads 1 while it holds.
execute if score {{score:flag/hall-open}} matches 1 run scoreboard players add #hall_open_turns gallery.count 1
execute store result score #crossings_seen gallery.count run scoreboard players get {{score:state/gallery-crossings}}
execute if score {{score:condition/hall-unsealed}} matches 1 run scoreboard players add #unsealed_turns gallery.count 1
