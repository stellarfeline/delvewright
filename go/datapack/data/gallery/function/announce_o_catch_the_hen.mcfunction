tellraw @a {"bold":true,"color":"yellow","fallback":"New objective: %s","translate":"delve.gallery.delvewright.ui.objective.new","with":[{"bold":false,"color":"gold","fallback":"Clear the lane of the hen","translate":"delve.gallery.obj.long-hall.catch-the-hen.title"}]}
tellraw @a {"color":"gray","fallback":"A hen is loose in the lane by the door; the donkey there will carry you to her.","italic":true,"translate":"delve.gallery.obj.long-hall.catch-the-hen.hint"}
execute as @a at @s run playsound minecraft:block.note_block.pling player @s
scoreboard players set #party dw.ann_catch_the_hen 1
