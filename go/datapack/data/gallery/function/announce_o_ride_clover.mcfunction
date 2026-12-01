tellraw @a {"bold":true,"color":"yellow","fallback":"New objective: %s","translate":"delve.gallery.delvewright.ui.objective.new","with":[{"bold":false,"color":"gold","fallback":"Pick up the feather","translate":"delve.gallery.obj.long-hall.ride-clover.title"}]}
tellraw @a {"color":"gray","fallback":"It lies where the hen was caught; the saddled pig by the door will carry you back across the yard.","italic":true,"translate":"delve.gallery.obj.long-hall.ride-clover.hint"}
execute as @a at @s run playsound minecraft:block.note_block.pling player @s
scoreboard players set #party dw.ann_ride_clover 1
