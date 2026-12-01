execute if score #party dw.o_land_the_spark matches 1 run return 0
scoreboard players set #party dw.o_land_the_spark 1
tellraw @a {"color":"dark_gray","text":"[dw:complete gallery obj/land-the-spark]"}
tellraw @a {"color":"green","fallback":"Objective complete: %s","translate":"delve.gallery.delvewright.ui.objective.complete","with":[{"color":"white","fallback":"Hit the yard's hen with the Tide Spark","translate":"delve.gallery.obj.long-hall.land-the-spark.title"}]}
execute as @a at @s run playsound minecraft:entity.experience_orb.pickup player @s
function gallery:check_q_long_hall
