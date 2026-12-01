tag @a[x=23,dx=0,y=67,dy=0,z=12,dz=0,tag=!dw_cutscene] add dw_asm_sentinel_struck
execute as @a[tag=dw_asm_sentinel_struck] run damage @s 2 minecraft:generic
tag @a[tag=dw_asm_sentinel_struck] remove dw_asm_sentinel_struck
playsound minecraft:block.anvil.land block @a 23 67 12
function gallery:count/mark
execute as @a at @s run function gallery:count/cheer
execute as @e[tag=dw_actor_hall_usher] at @s run function gallery:count/bow
