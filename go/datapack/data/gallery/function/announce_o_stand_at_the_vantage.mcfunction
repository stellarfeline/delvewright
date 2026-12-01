tellraw @a {"bold":true,"color":"yellow","fallback":"New objective: %s","translate":"delve.gallery.delvewright.ui.objective.new","with":[{"bold":false,"color":"gold","fallback":"Look down the hall","translate":"delve.gallery.obj.the-reliquary.stand-at-the-vantage.title"}]}
tellraw @a {"color":"gray","fallback":"At the far end of the hall, where it can be seen whole.","italic":true,"translate":"delve.gallery.obj.the-reliquary.stand-at-the-vantage.hint"}
execute as @a at @s run playsound minecraft:block.note_block.pling player @s
scoreboard players set #party dw.ann_stand_at_the_vantage 1
