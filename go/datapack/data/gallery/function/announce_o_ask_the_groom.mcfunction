tellraw @a {"bold":true,"color":"yellow","fallback":"New objective: %s","translate":"delve.gallery.delvewright.ui.objective.new","with":[{"bold":false,"color":"gold","fallback":"Ask the groom","translate":"delve.gallery.obj.long-hall.ask-the-groom.title"}]}
tellraw @a {"color":"gray","fallback":"The groom is at the far end of the yard, past the stable; the mare will take you down it.","italic":true,"translate":"delve.gallery.obj.long-hall.ask-the-groom.hint"}
execute as @a at @s run playsound minecraft:block.note_block.pling player @s
scoreboard players set #party dw.ann_ask_the_groom 1
