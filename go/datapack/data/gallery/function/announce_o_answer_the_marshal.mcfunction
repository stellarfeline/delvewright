tellraw @a {"bold":true,"color":"yellow","fallback":"New objective: %s","translate":"delve.gallery.delvewright.ui.objective.new","with":[{"bold":false,"color":"gold","fallback":"Report to the Marshal","translate":"delve.gallery.obj.far-hall.answer-the-marshal.title"}]}
tellraw @a {"color":"gray","fallback":"She is at the muster line, and she wants the lectern accounted for.","italic":true,"translate":"delve.gallery.obj.far-hall.answer-the-marshal.hint"}
execute as @a at @s run playsound minecraft:block.note_block.pling player @s
scoreboard players set #party dw.ann_answer_the_marshal 1
