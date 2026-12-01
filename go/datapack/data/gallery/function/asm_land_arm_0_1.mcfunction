tag @a[x=6,dx=1,y=67,dy=0,z=10,dz=0,tag=!dw_cutscene] add dw_asm_arm_struck
tag @a[x=3,dx=4,y=67,dy=0,z=11,dz=0,tag=!dw_cutscene] add dw_asm_arm_struck
tag @a[x=3,dx=1,y=67,dy=0,z=12,dz=0,tag=!dw_cutscene] add dw_asm_arm_struck
execute as @a[tag=dw_asm_arm_struck] run damage @s 1 minecraft:generic
tag @a[tag=dw_asm_arm_struck] remove dw_asm_arm_struck
playsound minecraft:block.anvil.land block @a 7 67 12
