tellraw @a {"bold":true,"color":"yellow","fallback":"New objective: %s","translate":"delve.gallery.delvewright.ui.objective.new","with":[{"bold":false,"color":"gold","fallback":"Walk the culvert","translate":"delve.gallery.obj.long-hall.walk-the-culvert.title"}]}
tellraw @a {"color":"gray","fallback":"The trough has drained, and the low culvert beside it is clear.","italic":true,"translate":"delve.gallery.obj.long-hall.walk-the-culvert.hint"}
execute as @a at @s run playsound minecraft:block.note_block.pling player @s
scoreboard players set #party dw.ann_walk_the_culvert 1
