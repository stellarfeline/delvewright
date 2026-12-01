tellraw @a {"bold":true,"color":"yellow","fallback":"New objective: %s","translate":"delve.gallery.delvewright.ui.objective.new","with":[{"bold":false,"color":"gold","fallback":"Throw two levers","translate":"delve.gallery.obj.long-hall.throw-the-levers.title"}]}
tellraw @a {"color":"gray","fallback":"Two of the three levers by the trough open the vault; the third must stay down.","italic":true,"translate":"delve.gallery.obj.long-hall.throw-the-levers.hint"}
execute as @a at @s run playsound minecraft:block.note_block.pling player @s
scoreboard players set #party dw.ann_throw_the_levers 1
