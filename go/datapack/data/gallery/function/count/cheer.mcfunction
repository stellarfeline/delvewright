# Each player the count reaches keeps a cheer of their own; one holding the Tide Spark adds to the sparks.
scoreboard players add @s gallery.count 1
execute if predicate gallery:count/holds_the_spark run scoreboard players add #sparks gallery.count 1
execute at @s run playsound minecraft:block.note_block.chime master @s ~ ~ ~ 0.6 1.4
