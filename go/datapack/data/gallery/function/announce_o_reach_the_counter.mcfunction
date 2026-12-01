tellraw @a {"bold":true,"color":"yellow","fallback":"New objective: %s","translate":"delve.gallery.delvewright.ui.objective.new","with":[{"bold":false,"color":"gold","fallback":"Reach the counter","translate":"delve.gallery.obj.near-hall.reach-the-counter.title"}]}
tellraw @a {"color":"gray","fallback":"The Factor, the hall's trader, keeps the counter in the near hall.","italic":true,"translate":"delve.gallery.obj.near-hall.reach-the-counter.hint"}
execute as @a at @s run playsound minecraft:block.note_block.pling player @s
scoreboard players set #party dw.ann_reach_the_counter 1
