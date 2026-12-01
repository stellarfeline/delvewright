tellraw @a {"bold":true,"color":"yellow","fallback":"New objective: %s","translate":"delve.gallery.delvewright.ui.objective.new","with":[{"bold":false,"color":"gold","fallback":"Throw the sluice lever","translate":"delve.gallery.obj.long-hall.row-the-basin.title"}]}
tellraw @a {"color":"gray","fallback":"The lever is set in the wall past the basin; the boat is moored on it.","italic":true,"translate":"delve.gallery.obj.long-hall.row-the-basin.hint"}
execute as @a at @s run playsound minecraft:block.note_block.pling player @s
scoreboard players set #party dw.ann_row_the_basin 1
