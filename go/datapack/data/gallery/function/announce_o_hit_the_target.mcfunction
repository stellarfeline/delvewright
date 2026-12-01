tellraw @a {"bold":true,"color":"yellow","fallback":"New objective: %s","translate":"delve.gallery.delvewright.ui.objective.new","with":[{"bold":false,"color":"gold","fallback":"Hit the target","translate":"delve.gallery.obj.long-hall.hit-the-target.title"}]}
tellraw @a {"color":"gray","fallback":"A target is set in the vault wall beside its barred door; put an arrow in its centre.","italic":true,"translate":"delve.gallery.obj.long-hall.hit-the-target.hint"}
execute as @a at @s run playsound minecraft:block.note_block.pling player @s
scoreboard players set #party dw.ann_hit_the_target 1
