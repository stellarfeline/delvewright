tellraw @a {"bold":true,"color":"yellow","fallback":"New objective: %s","translate":"delve.gallery.delvewright.ui.objective.new","with":[{"bold":false,"color":"gold","fallback":"Hear the hall fall quiet","translate":"delve.gallery.obj.far-hall.hear-the-hall-fall-quiet.title"}]}
tellraw @a {"color":"gray","fallback":"The muster is down.","italic":true,"translate":"delve.gallery.obj.far-hall.hear-the-hall-fall-quiet.hint"}
execute as @a at @s run playsound minecraft:block.note_block.pling player @s
scoreboard players set #party dw.ann_hear_the_hall_fall_quiet 1
