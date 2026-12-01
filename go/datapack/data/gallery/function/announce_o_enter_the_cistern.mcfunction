tellraw @a {"bold":true,"color":"yellow","fallback":"New objective: %s","translate":"delve.gallery.delvewright.ui.objective.new","with":[{"bold":false,"color":"gold","fallback":"Enter the cistern","translate":"delve.gallery.obj.long-hall.enter-the-cistern.title"}]}
tellraw @a {"color":"gray","fallback":"A doorway in the vault's far wall opens on the cistern.","italic":true,"translate":"delve.gallery.obj.long-hall.enter-the-cistern.hint"}
execute as @a at @s run playsound minecraft:block.note_block.pling player @s
scoreboard players set #party dw.ann_enter_the_cistern 1
