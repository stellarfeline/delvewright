tellraw @a {"bold":true,"color":"yellow","fallback":"New objective: %s","translate":"delve.gallery.delvewright.ui.objective.new","with":[{"bold":false,"color":"gold","fallback":"Stand on the plate","translate":"delve.gallery.obj.long-hall.stand-on-the-plate.title"}]}
tellraw @a {"color":"gray","fallback":"A stone plate lies in the middle of the works' floor; stand on it.","italic":true,"translate":"delve.gallery.obj.long-hall.stand-on-the-plate.hint"}
execute as @a at @s run playsound minecraft:block.note_block.pling player @s
scoreboard players set #party dw.ann_stand_on_the_plate 1
