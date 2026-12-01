tellraw @a {"bold":true,"color":"yellow","fallback":"New objective: %s","translate":"delve.gallery.delvewright.ui.objective.new","with":[{"bold":false,"color":"gold","fallback":"Look into the other side bay","translate":"delve.gallery.obj.the-reliquary.look-in-the-west-bay.title"}]}
tellraw @a {"color":"gray","fallback":"The other arch, on the far side of the ferry's deck.","italic":true,"translate":"delve.gallery.obj.the-reliquary.look-in-the-west-bay.hint"}
execute as @a at @s run playsound minecraft:block.note_block.pling player @s
scoreboard players set #party dw.ann_look_in_the_west_bay 1
