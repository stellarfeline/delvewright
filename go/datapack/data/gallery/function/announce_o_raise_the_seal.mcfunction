tellraw @a {"bold":true,"color":"yellow","fallback":"New objective: %s","translate":"delve.gallery.delvewright.ui.objective.new","with":[{"bold":false,"color":"gold","fallback":"Take the seal up in the hall","translate":"delve.gallery.obj.near-hall.raise-the-seal.title"}]}
tellraw @a {"color":"gray","fallback":"In the hall, with the seal in hand.","italic":true,"translate":"delve.gallery.obj.near-hall.raise-the-seal.hint"}
execute as @a at @s run playsound minecraft:block.note_block.pling player @s
scoreboard players set #party dw.ann_raise_the_seal 1
