tellraw @a {"bold":true,"color":"yellow","fallback":"New objective: %s","translate":"delve.gallery.delvewright.ui.objective.new","with":[{"bold":false,"color":"gold","fallback":"Climb onto the cabin's roof","translate":"delve.gallery.obj.far-hall.climb-onto-the-cabin.title"}]}
tellraw @a {"color":"gray","fallback":"Up the ladder on the cabin's wall.","italic":true,"translate":"delve.gallery.obj.far-hall.climb-onto-the-cabin.hint"}
execute as @a at @s run playsound minecraft:block.note_block.pling player @s
scoreboard players set #party dw.ann_climb_onto_the_cabin 1
