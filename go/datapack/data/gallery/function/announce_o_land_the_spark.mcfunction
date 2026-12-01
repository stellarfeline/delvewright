tellraw @a {"bold":true,"color":"yellow","fallback":"New objective: %s","translate":"delve.gallery.delvewright.ui.objective.new","with":[{"bold":false,"color":"gold","fallback":"Hit the yard's hen with the Tide Spark","translate":"delve.gallery.obj.long-hall.land-the-spark.title"}]}
tellraw @a {"color":"gray","fallback":"The blade the Tide Spark is on answers a blow it lands.","italic":true,"translate":"delve.gallery.obj.long-hall.land-the-spark.hint"}
execute as @a at @s run playsound minecraft:block.note_block.pling player @s
scoreboard players set #party dw.ann_land_the_spark 1
