tellraw @a {"bold":true,"color":"yellow","fallback":"New objective: %s","translate":"delve.gallery.delvewright.ui.objective.new","with":[{"bold":false,"color":"gold","fallback":"Get two salmon off the slip","translate":"delve.gallery.obj.long-hall.fish-off-the-slip.title"}]}
tellraw @a {"color":"gray","fallback":"Salmon run in the basin; cast a line from the slip where the boat is moored.","italic":true,"translate":"delve.gallery.obj.long-hall.fish-off-the-slip.hint"}
execute as @a at @s run playsound minecraft:block.note_block.pling player @s
scoreboard players set #party dw.ann_fish_off_the_slip 1
