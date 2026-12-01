tellraw @a {"bold":true,"color":"yellow","fallback":"New objective: %s","translate":"delve.gallery.delvewright.ui.objective.new","with":[{"bold":false,"color":"gold","fallback":"Go to the mouth of the well","translate":"delve.gallery.obj.the-reliquary.look-into-the-well.title"}]}
tellraw @a {"color":"gray","fallback":"The well is in a corner of the reliquary.","italic":true,"translate":"delve.gallery.obj.the-reliquary.look-into-the-well.hint"}
execute as @a at @s run playsound minecraft:block.note_block.pling player @s
scoreboard players set #party dw.ann_look_into_the_well 1
