tellraw @a {"bold":true,"color":"yellow","fallback":"New objective: %s","translate":"delve.gallery.delvewright.ui.objective.new","with":[{"bold":false,"color":"gold","fallback":"Reach the vault","translate":"delve.gallery.obj.long-hall.enter-the-vault.title"}]}
tellraw @a {"color":"gray","fallback":"The vault past the barred door is open.","italic":true,"translate":"delve.gallery.obj.long-hall.enter-the-vault.hint"}
execute as @a at @s run playsound minecraft:block.note_block.pling player @s
scoreboard players set #party dw.ann_enter_the_vault 1
