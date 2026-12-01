tellraw @a {"bold":true,"color":"yellow","fallback":"New objective: %s","translate":"delve.gallery.delvewright.ui.objective.new","with":[{"bold":false,"color":"gold","fallback":"Take the muster's bone","translate":"delve.gallery.obj.far-hall.take-the-bone.title"}]}
tellraw @a {"color":"gray","fallback":"It is where the muster fell.","italic":true,"translate":"delve.gallery.obj.far-hall.take-the-bone.hint"}
execute as @a at @s run playsound minecraft:block.note_block.pling player @s
scoreboard players set #party dw.ann_take_the_bone 1
