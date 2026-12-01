tellraw @a {"bold":true,"color":"yellow","fallback":"New objective: %s","translate":"delve.gallery.delvewright.ui.objective.new","with":[{"bold":false,"color":"gold","fallback":"Walk the long gallery","translate":"delve.gallery.obj.far-hall.walk-the-long-gallery.title"}]}
tellraw @a {"color":"gray","fallback":"Up the stair by the far wall. The gallery repeats until it has been walked enough.","italic":true,"translate":"delve.gallery.obj.far-hall.walk-the-long-gallery.hint"}
execute as @a at @s run playsound minecraft:block.note_block.pling player @s
scoreboard players set #party dw.ann_walk_the_long_gallery 1
