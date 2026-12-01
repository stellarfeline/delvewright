tellraw @a {"bold":true,"color":"yellow","fallback":"New objective: %s","translate":"delve.gallery.delvewright.ui.objective.new","with":[{"bold":false,"color":"gold","fallback":"Return to the hall","translate":"delve.gallery.obj.far-hall.back-in-the-hall.title"}]}
tellraw @a {"color":"gray","fallback":"Back through the arch you came in by.","italic":true,"translate":"delve.gallery.obj.far-hall.back-in-the-hall.hint"}
execute as @a at @s run playsound minecraft:block.note_block.pling player @s
scoreboard players set #party dw.ann_back_in_the_hall 1
