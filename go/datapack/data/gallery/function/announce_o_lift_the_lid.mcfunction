tellraw @a {"bold":true,"color":"yellow","fallback":"New objective: %s","translate":"delve.gallery.delvewright.ui.objective.new","with":[{"bold":false,"color":"gold","fallback":"Lift the reliquary lid","translate":"delve.gallery.obj.the-reliquary.lift-the-lid.title"}]}
tellraw @a {"color":"gray","fallback":"The reliquary chest sits against the far hall's wall, by the bay door.","italic":true,"translate":"delve.gallery.obj.the-reliquary.lift-the-lid.hint"}
execute as @a at @s run playsound minecraft:block.note_block.pling player @s
scoreboard players set #party dw.ann_lift_the_lid 1
