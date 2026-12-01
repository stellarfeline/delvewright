# The Curator's Count: a side game that keeps its own score, opened from the story by `run`.
scoreboard objectives add gallery.count dummy
scoreboard players set #rounds gallery.count 0
particle minecraft:end_rod 15 67 9 0.3 0.6 0.3 0 16
function #gallery:count/turn
