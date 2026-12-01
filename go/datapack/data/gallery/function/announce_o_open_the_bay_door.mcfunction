tellraw @a {"bold":true,"color":"yellow","fallback":"New objective: %s","translate":"delve.gallery.delvewright.ui.objective.new","with":[{"bold":false,"color":"gold","fallback":"Open the bay door","translate":"delve.gallery.obj.the-reliquary.open-the-bay-door.title"}]}
tellraw @a {"color":"gray","fallback":"The bay door stands on its own in the far hall's corner past the bay; the knocker is on the floor beside the wall.","italic":true,"translate":"delve.gallery.obj.the-reliquary.open-the-bay-door.hint"}
execute as @a at @s run playsound minecraft:block.note_block.pling player @s
scoreboard players set #party dw.ann_open_the_bay_door 1
