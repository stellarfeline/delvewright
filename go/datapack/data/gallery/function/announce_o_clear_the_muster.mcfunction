tellraw @a {"bold":true,"color":"yellow","fallback":"New objective: %s","translate":"delve.gallery.delvewright.ui.objective.new","with":[{"bold":false,"color":"gold","fallback":"Clear the muster","translate":"delve.gallery.obj.far-hall.clear-the-muster.title"}]}
tellraw @a {"color":"gray","fallback":"They are at the muster line.","italic":true,"translate":"delve.gallery.obj.far-hall.clear-the-muster.hint"}
execute as @a at @s run playsound minecraft:block.note_block.pling player @s
scoreboard players set #party dw.ann_clear_the_muster 1
