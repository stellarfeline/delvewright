tellraw @a {"bold":true,"color":"yellow","fallback":"New objective: %s","translate":"delve.gallery.delvewright.ui.objective.new","with":[{"bold":false,"color":"gold","fallback":"Cross to the ferry cabin","translate":"delve.gallery.obj.far-hall.cross-the-strait.title"}]}
tellraw @a {"color":"gray","fallback":"Cross on the ferry to the cabin on the far shore.","italic":true,"translate":"delve.gallery.obj.far-hall.cross-the-strait.hint"}
execute as @a at @s run playsound minecraft:block.note_block.pling player @s
scoreboard players set #party dw.ann_cross_the_strait 1
