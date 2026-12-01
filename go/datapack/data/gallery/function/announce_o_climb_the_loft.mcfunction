tellraw @a {"bold":true,"color":"yellow","fallback":"New objective: %s","translate":"delve.gallery.delvewright.ui.objective.new","with":[{"bold":false,"color":"gold","fallback":"Climb to the mezzanine","translate":"delve.gallery.obj.far-hall.climb-the-loft.title"}]}
tellraw @a {"color":"gray","fallback":"Up the flight, once its treads are back.","italic":true,"translate":"delve.gallery.obj.far-hall.climb-the-loft.hint"}
execute as @a at @s run playsound minecraft:block.note_block.pling player @s
scoreboard players set #party dw.ann_climb_the_loft 1
