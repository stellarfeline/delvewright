scoreboard players set #trapfire_plate dw.sys 1
execute unless items block 15 67 30 container.0 minecraft:arrow run playsound minecraft:block.dispenser.fail block @a 15.500000 67.500000 30.500000 1.0 1.2
execute if items block 15 67 30 container.0 minecraft:arrow run function gallery:trap_dispense_plate
execute unless score #party dw.f_hall_sealed matches 1 if score #party dw.s_labels_read matches ..9 run title @a actionbar {"fallback":"A plate clicks under the flagstone.","translate":"delve.gallery.fx.trap.plate.0.narrate"}
function gallery:count/mark
execute as @a at @s run function gallery:count/cheer
execute as @e[tag=dw_actor_hall_usher] at @s run function gallery:count/bow
