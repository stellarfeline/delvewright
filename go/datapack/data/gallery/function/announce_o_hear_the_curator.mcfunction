tellraw @a {"bold":true,"color":"yellow","fallback":"New objective: %s","translate":"delve.gallery.delvewright.ui.objective.new","with":[{"bold":false,"color":"gold","fallback":"Talk to the Curator","translate":"delve.gallery.obj.near-hall.hear-the-curator.title"}]}
tellraw @a {"color":"gray","fallback":"The Curator stands at the lectern.","italic":true,"translate":"delve.gallery.obj.near-hall.hear-the-curator.hint"}
execute as @a at @s run playsound minecraft:block.note_block.pling player @s
scoreboard players set #party dw.ann_hear_the_curator 1
