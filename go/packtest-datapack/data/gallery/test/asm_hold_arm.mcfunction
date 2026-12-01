#> The Gallery: a clip the story plays on assembly `assembly/arm` holds while a body stands in its arming region, and only `arm-strikes` begins the next wind-up (spec-0094)
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
tag @p add dw_asm_hold_arm
kill @e[tag=dw_asm_arm]
scoreboard players set #asm_arm_live dw.sys 0
function gallery:asm_spawn_arm
tp @a[tag=dw_asm_hold_arm,limit=1] 7.5 67 12.5
scoreboard players set #asm_arm_sm dw.sys 0
scoreboard players set #asm_arm_step dw.sys 0
function gallery:asm_cue_arm_1
function gallery:asm_tick_arm
assert score #asm_arm_sm dw.sys matches 0
assert score #asm_arm_clip dw.sys matches 1
function gallery:asm_rearm_arm
function gallery:asm_tick_arm
assert score #asm_arm_sm dw.sys matches 1
function gallery:asm_despawn_arm
tag @a[tag=dw_asm_hold_arm,limit=1] remove dw_asm_hold_arm
