# The Curator's Count, in a world with no hall: it opens with no spark at the pedestal.
scoreboard objectives add gallery.count dummy
scoreboard players set #rounds gallery.count 0
function #{{own:count/turn}}
