tellraw @a {"bold":true,"color":"yellow","fallback":"New objective: %s","translate":"delve.gallery.delvewright.ui.objective.new","with":[{"bold":false,"color":"gold","fallback":"Lay an emerald on the counter","translate":"delve.gallery.obj.near-hall.lay-an-emerald.title"}]}
tellraw @a {"color":"gray","fallback":"The Factor's tray sits at the far end of the counter from the stall.","italic":true,"translate":"delve.gallery.obj.near-hall.lay-an-emerald.hint"}
execute as @a at @s run playsound minecraft:block.note_block.pling player @s
scoreboard players set #party dw.ann_lay_an_emerald 1
