kill @e[tag=dw_asm_arm]
summon minecraft:item_display 2.5 67 12.5 {Tags:["dw_fixture","dw_asm_arm","dw_asm_arm_root"],view_range:1.04f}
summon minecraft:block_display 2.5 67 12.5 {Tags:["dw_fixture","dw_asm_arm","dw_asm_arm_part","dw_asm_arm_p0"],block_state:{Name:"minecraft:polished_deepslate"},interpolation_duration:10,transformation:{translation:[-0.4000f,0.0000f,0.4000f],left_rotation:[0.0000f,0.7071f,0.0000f,0.7071f],scale:[0.8000f,1.6000f,0.8000f],right_rotation:[0.0000f,0.0000f,0.0000f,1.0000f]},view_range:1.04f}
ride @e[tag=dw_asm_arm_p0,limit=1] mount @e[tag=dw_asm_arm_root,limit=1]
summon minecraft:block_display 2.5 67 12.5 {Tags:["dw_fixture","dw_asm_arm","dw_asm_arm_part","dw_asm_arm_p1"],block_state:{Name:"minecraft:polished_blackstone"},interpolation_duration:10,transformation:{translation:[-0.2500f,1.6000f,0.2500f],left_rotation:[0.0000f,0.7071f,0.0000f,0.7071f],scale:[0.5000f,2.5000f,0.5000f],right_rotation:[0.0000f,0.0000f,0.0000f,1.0000f]},view_range:1.04f}
ride @e[tag=dw_asm_arm_p1,limit=1] mount @e[tag=dw_asm_arm_root,limit=1]
scoreboard players set #asm_arm_live dw.sys 1
scoreboard players set #asm_arm_sm dw.sys 0
scoreboard players set #asm_arm_step dw.sys 0
scoreboard players set #asm_arm_aim dw.sys 0
scoreboard players set #asm_arm_armed dw.sys 1
scoreboard players set #asm_arm_base dw.sys 1
function gallery:asm_resume_arm
