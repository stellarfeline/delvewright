tellraw @a {"bold":true,"color":"yellow","fallback":"New objective: %s","translate":"delve.gallery.delvewright.ui.objective.new","with":[{"bold":false,"color":"gold","fallback":"Take the catch from the floating crate","translate":"delve.gallery.obj.long-hall.open-the-crate.title"}]}
tellraw @a {"color":"gray","fallback":"A crate floats in the basin's far corner; take the catch from it, still in the boat.","italic":true,"translate":"delve.gallery.obj.long-hall.open-the-crate.hint"}
execute as @a at @s run playsound minecraft:block.note_block.pling player @s
scoreboard players set #party dw.ann_open_the_crate 1
