tellraw @a {"bold":true,"color":"yellow","fallback":"New objective: %s","translate":"delve.gallery.delvewright.ui.objective.new","with":[{"bold":false,"color":"gold","fallback":"Collect the bay's axolotl in a bucket","translate":"delve.gallery.obj.the-reliquary.scoop-the-axolotl.title"}]}
tellraw @a {"color":"gray","fallback":"The axolotl on the side bay's floor goes into a bucket of water.","italic":true,"translate":"delve.gallery.obj.the-reliquary.scoop-the-axolotl.hint"}
execute as @a at @s run playsound minecraft:block.note_block.pling player @s
scoreboard players set #party dw.ann_scoop_the_axolotl 1
