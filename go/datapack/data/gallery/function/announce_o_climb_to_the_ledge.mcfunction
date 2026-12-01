tellraw @a {"bold":true,"color":"yellow","fallback":"New objective: %s","translate":"delve.gallery.delvewright.ui.objective.new","with":[{"bold":false,"color":"gold","fallback":"Swim to the ledge","translate":"delve.gallery.obj.long-hall.climb-to-the-ledge.title"}]}
tellraw @a {"color":"gray","fallback":"The water has risen to the foot of the ledge across the pit.","italic":true,"translate":"delve.gallery.obj.long-hall.climb-to-the-ledge.hint"}
execute as @a at @s run playsound minecraft:block.note_block.pling player @s
scoreboard players set #party dw.ann_climb_to_the_ledge 1
