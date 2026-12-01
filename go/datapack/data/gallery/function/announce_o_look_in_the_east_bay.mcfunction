tellraw @a {"bold":true,"color":"yellow","fallback":"New objective: %s","translate":"delve.gallery.delvewright.ui.objective.new","with":[{"bold":false,"color":"gold","fallback":"Look into one side bay","translate":"delve.gallery.obj.the-reliquary.look-in-the-east-bay.title"}]}
tellraw @a {"color":"gray","fallback":"Through the arch at the side of the reliquary.","italic":true,"translate":"delve.gallery.obj.the-reliquary.look-in-the-east-bay.hint"}
execute as @a at @s run playsound minecraft:block.note_block.pling player @s
scoreboard players set #party dw.ann_look_in_the_east_bay 1
