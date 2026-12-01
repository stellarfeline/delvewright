#> The Gallery: assembly `assembly/sentinel`'s strike lands, counts the landing, and returns the machine to idle (spec-0082)
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
kill @e[tag=dw_asm_sentinel]
scoreboard players set #asm_sentinel_live dw.sys 0
function gallery:asm_spawn_sentinel
scoreboard players set #asm_sentinel_lands dw.sys 0
scoreboard players set #asm_sentinel_sm dw.sys 3
scoreboard players set #asm_sentinel_step dw.sys 0
function gallery:asm_land_sentinel
assert score #asm_sentinel_lands dw.sys matches 1
assert score #asm_sentinel_sm dw.sys matches 0
assert score #asm_sentinel_step dw.sys matches 0
function gallery:asm_despawn_sentinel
