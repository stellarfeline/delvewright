#> The Gallery: a clip the story plays on assembly `assembly/sentinel` holds while a body stands in its arming region, and only `arm-strikes` begins the next wind-up (spec-0094)
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
tag @p add dw_asm_hold_sentinel
kill @e[tag=dw_asm_sentinel]
scoreboard players set #asm_sentinel_live dw.sys 0
function gallery:asm_spawn_sentinel
tp @a[tag=dw_asm_hold_sentinel,limit=1] 23.5 67 12.5
scoreboard players set #asm_sentinel_sm dw.sys 0
scoreboard players set #asm_sentinel_step dw.sys 0
function gallery:asm_cue_sentinel_1
function gallery:asm_tick_sentinel
assert score #asm_sentinel_sm dw.sys matches 0
assert score #asm_sentinel_clip dw.sys matches 1
function gallery:asm_rearm_sentinel
function gallery:asm_tick_sentinel
assert score #asm_sentinel_sm dw.sys matches 1
function gallery:asm_despawn_sentinel
tag @a[tag=dw_asm_hold_sentinel,limit=1] remove dw_asm_hold_sentinel
