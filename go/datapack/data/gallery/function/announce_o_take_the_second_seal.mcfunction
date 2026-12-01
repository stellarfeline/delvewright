tellraw @a {"bold":true,"color":"yellow","fallback":"New objective: %s","translate":"delve.gallery.delvewright.ui.objective.new","with":[{"bold":false,"color":"gold","fallback":"Take the second seal","translate":"delve.gallery.obj.near-hall.take-the-second-seal.title"}]}
tellraw @a {"color":"gray","fallback":"The same seal hangs a second time, two frames along the wall.","italic":true,"translate":"delve.gallery.obj.near-hall.take-the-second-seal.hint"}
execute as @a at @s run playsound minecraft:block.note_block.pling player @s
scoreboard players set #party dw.ann_take_the_second_seal 1
