tellraw @a {"bold":true,"color":"yellow","fallback":"New objective: %s","translate":"delve.gallery.delvewright.ui.objective.new","with":[{"bold":false,"color":"gold","fallback":"Take the emeralds","translate":"delve.gallery.obj.near-hall.take-the-emeralds.title"}]}
tellraw @a {"color":"gray","fallback":"Four of them, in the case.","italic":true,"translate":"delve.gallery.obj.near-hall.take-the-emeralds.hint"}
execute as @a at @s run playsound minecraft:block.note_block.pling player @s
scoreboard players set #party dw.ann_take_the_emeralds 1
