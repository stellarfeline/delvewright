tag @a[x=3,dx=0,y=67,dy=0,z=12,dz=0,tag=!dw_cutscene] add dw_asm_arm_struck
tag @a[x=3,dx=2,y=67,dy=0,z=13,dz=0,tag=!dw_cutscene] add dw_asm_arm_struck
tag @a[x=4,dx=2,y=67,dy=0,z=14,dz=0,tag=!dw_cutscene] add dw_asm_arm_struck
tag @a[x=5,dx=0,y=67,dy=0,z=15,dz=0,tag=!dw_cutscene] add dw_asm_arm_struck
execute as @a[tag=dw_asm_arm_struck] run damage @s 1 minecraft:generic
tag @a[tag=dw_asm_arm_struck] remove dw_asm_arm_struck
playsound minecraft:block.anvil.land block @a 7 67 12
