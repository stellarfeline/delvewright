tellraw @a {"bold":true,"color":"yellow","fallback":"New objective: %s","translate":"delve.gallery.delvewright.ui.objective.new","with":[{"bold":false,"color":"gold","fallback":"Look back from the entry","translate":"delve.gallery.obj.the-reliquary.stand-at-the-arrival.title"}]}
tellraw @a {"color":"gray","fallback":"Back at the near hall's entry, where the party came in.","italic":true,"translate":"delve.gallery.obj.the-reliquary.stand-at-the-arrival.hint"}
execute as @a at @s run playsound minecraft:block.note_block.pling player @s
scoreboard players set #party dw.ann_stand_at_the_arrival 1
