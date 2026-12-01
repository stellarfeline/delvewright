kill @e[tag=dw_asm_sentinel]
summon minecraft:item_display 23.5 67 12.5 {Tags:["dw_fixture","dw_asm_sentinel","dw_asm_sentinel_root"],view_range:3.00f}
summon minecraft:block_display 23.5 67 12.5 {Tags:["dw_fixture","dw_asm_sentinel","dw_asm_sentinel_part","dw_asm_sentinel_p0"],block_state:{Name:"minecraft:polished_deepslate"},interpolation_duration:10,transformation:{translation:[0.5000f,0.0000f,-0.5000f],left_rotation:[0.0000f,-0.7071f,0.0000f,0.7071f],scale:[1.0000f,1.0000f,1.0000f],right_rotation:[0.0000f,0.0000f,0.0000f,1.0000f]},view_range:3.00f}
ride @e[tag=dw_asm_sentinel_p0,limit=1] mount @e[tag=dw_asm_sentinel_root,limit=1]
summon minecraft:block_display 23.5 67 12.5 {Tags:["dw_fixture","dw_asm_sentinel","dw_asm_sentinel_part","dw_asm_sentinel_p1"],block_state:{Name:"minecraft:deepslate_tiles"},interpolation_duration:10,transformation:{translation:[0.4500f,1.0000f,-0.4500f],left_rotation:[0.0000f,-0.7071f,0.0000f,0.7071f],scale:[0.9000f,1.0000f,0.9000f],right_rotation:[0.0000f,0.0000f,0.0000f,1.0000f]},view_range:3.00f}
ride @e[tag=dw_asm_sentinel_p1,limit=1] mount @e[tag=dw_asm_sentinel_root,limit=1]
summon minecraft:block_display 23.5 67 12.5 {Tags:["dw_fixture","dw_asm_sentinel","dw_asm_sentinel_part","dw_asm_sentinel_p2"],block_state:{Name:"minecraft:chiseled_deepslate"},interpolation_duration:10,transformation:{translation:[0.3000f,2.0000f,-0.3000f],left_rotation:[0.0000f,-0.7071f,0.0000f,0.7071f],scale:[0.6000f,0.6000f,0.6000f],right_rotation:[0.0000f,0.0000f,0.0000f,1.0000f]},view_range:3.00f}
ride @e[tag=dw_asm_sentinel_p2,limit=1] mount @e[tag=dw_asm_sentinel_root,limit=1]
summon minecraft:block_display 23.5 67 12.5 {Tags:["dw_fixture","dw_asm_sentinel","dw_asm_sentinel_part","dw_asm_sentinel_p3"],block_state:{Name:"minecraft:polished_blackstone"},interpolation_duration:10,transformation:{translation:[0.1500f,0.2000f,0.5500f],left_rotation:[0.0000f,-0.7071f,0.0000f,0.7071f],scale:[0.3000f,1.4000f,0.3000f],right_rotation:[0.0000f,0.0000f,0.0000f,1.0000f]},view_range:3.00f}
ride @e[tag=dw_asm_sentinel_p3,limit=1] mount @e[tag=dw_asm_sentinel_root,limit=1]
summon minecraft:interaction 23.5 67.99 12.5 {width:1.5f,height:2.51f,response:1b,Tags:["dw_fixture","dw_asm_sentinel","dw_asm_sentinel_hit"]}
scoreboard players set #asm_sentinel_live dw.sys 1
scoreboard players set #asm_sentinel_sm dw.sys 0
scoreboard players set #asm_sentinel_step dw.sys 0
scoreboard players set #asm_sentinel_aim dw.sys 0
scoreboard players set #asm_sentinel_armed dw.sys 1
scoreboard players set #asm_sentinel_base dw.sys 1
function gallery:asm_resume_sentinel
