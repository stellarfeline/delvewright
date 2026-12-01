tellraw @a {"bold":true,"color":"yellow","fallback":"New objective: %s","translate":"delve.gallery.delvewright.ui.objective.new","with":[{"bold":false,"color":"gold","fallback":"Open the case","translate":"delve.gallery.obj.near-hall.press-the-case.title"}]}
tellraw @a {"color":"gray","fallback":"The case stands in the middle of the near hall.","italic":true,"translate":"delve.gallery.obj.near-hall.press-the-case.hint"}
execute as @a at @s run playsound minecraft:block.note_block.pling player @s
scoreboard players set #party dw.ann_press_the_case 1
