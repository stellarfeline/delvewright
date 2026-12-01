tellraw @a {"bold":true,"color":"yellow","fallback":"New objective: %s","translate":"delve.gallery.delvewright.ui.objective.new","with":[{"bold":false,"color":"gold","fallback":"Enter the works","translate":"delve.gallery.obj.long-hall.enter-the-works.title"}]}
tellraw @a {"color":"gray","fallback":"A fence gate in the yard's far wall opens on the works.","italic":true,"translate":"delve.gallery.obj.long-hall.enter-the-works.hint"}
execute as @a at @s run playsound minecraft:block.note_block.pling player @s
scoreboard players set #party dw.ann_enter_the_works 1
