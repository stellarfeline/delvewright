tellraw @a {"bold":true,"color":"yellow","fallback":"New objective: %s","translate":"delve.gallery.delvewright.ui.objective.new","with":[{"bold":false,"color":"gold","fallback":"Lay a salmon on the rim","translate":"delve.gallery.obj.long-hall.lay-the-toll.title"}]}
tellraw @a {"color":"gray","fallback":"The basin takes a toll before you row: lay a salmon anywhere along its near rim.","italic":true,"translate":"delve.gallery.obj.long-hall.lay-the-toll.hint"}
execute as @a at @s run playsound minecraft:block.note_block.pling player @s
scoreboard players set #party dw.ann_lay_the_toll 1
