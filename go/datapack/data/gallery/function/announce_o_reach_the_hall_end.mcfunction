tellraw @a {"bold":true,"color":"yellow","fallback":"New objective: %s","translate":"delve.gallery.delvewright.ui.objective.new","with":[{"bold":false,"color":"gold","fallback":"Reach the light","translate":"delve.gallery.obj.long-hall.reach-the-hall-end.title"}]}
tellraw @a {"color":"gray","fallback":"Run the long hall to its far end.","italic":true,"translate":"delve.gallery.obj.long-hall.reach-the-hall-end.hint"}
execute as @a at @s run playsound minecraft:block.note_block.pling player @s
scoreboard players set #party dw.ann_reach_the_hall_end 1
