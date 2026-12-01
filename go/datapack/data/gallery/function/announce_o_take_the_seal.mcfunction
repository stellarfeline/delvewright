tellraw @a {"bold":true,"color":"yellow","fallback":"New objective: %s","translate":"delve.gallery.delvewright.ui.objective.new","with":[{"bold":false,"color":"gold","fallback":"Take the seal","translate":"delve.gallery.obj.near-hall.take-the-seal.title"}]}
tellraw @a {"color":"gray","fallback":"It hangs in a frame on the wall, beside an empty one.","italic":true,"translate":"delve.gallery.obj.near-hall.take-the-seal.hint"}
execute as @a at @s run playsound minecraft:block.note_block.pling player @s
scoreboard players set #party dw.ann_take_the_seal 1
