#> The Gallery: assembly `assembly/arm`'s strike lands, counts the landing, and returns the machine to idle (spec-0082)
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
kill @e[tag=dw_asm_arm]
scoreboard players set #asm_arm_live dw.sys 0
function gallery:asm_spawn_arm
scoreboard players set #asm_arm_lands dw.sys 0
scoreboard players set #asm_arm_sm dw.sys 3
scoreboard players set #asm_arm_step dw.sys 0
function gallery:asm_land_arm
assert score #asm_arm_lands dw.sys matches 1
assert score #asm_arm_sm dw.sys matches 0
assert score #asm_arm_step dw.sys matches 1
function gallery:asm_despawn_arm
