# The Curator's Count: a side game that keeps its own score, opened from the story by `run`.
scoreboard objectives add gallery.count dummy
scoreboard players set #rounds gallery.count 0
particle minecraft:end_rod {{pos:anchor/pedestal}} 0.3 0.6 0.3 0 16
function #{{own:count/turn}}
