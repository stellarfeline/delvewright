#> The Gallery: a blow on assembly `assembly/sentinel`'s hitbox fires `trigger/strike-the-sentinel` and moves `state/sentinel-hits` by 1 (spec-0082)
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
kill @e[tag=dw_asm_sentinel]
scoreboard players set #asm_sentinel_live dw.sys 0
function gallery:asm_spawn_sentinel
scoreboard players set #party dw.f_sentinel_sunk 0
scoreboard players set #trig_strike_the_sentinel dw.sys 0
scoreboard players set #party dw.s_sentinel_hits 0
data merge entity @e[tag=dw_asm_sentinel_hit,limit=1] {attack:{player:[I;0,0,0,1],timestamp:0L}}
execute unless score #party dw.f_sentinel_sunk matches 1 if entity @e[tag=dw_asm_sentinel_hit,nbt={attack:{}}] run function gallery:trig_strike_the_sentinel
execute as @e[tag=dw_asm_sentinel_hit] run data remove entity @s attack
assert score #party dw.s_sentinel_hits matches 1
scoreboard players set #party dw.f_sentinel_sunk 0
scoreboard players set #trig_strike_the_sentinel dw.sys 0
scoreboard players set #asm_sentinel_sm dw.sys 0
scoreboard players set #party dw.s_sentinel_hits 2
data merge entity @e[tag=dw_asm_sentinel_hit,limit=1] {attack:{player:[I;0,0,0,1],timestamp:0L}}
execute unless score #party dw.f_sentinel_sunk matches 1 if entity @e[tag=dw_asm_sentinel_hit,nbt={attack:{}}] run function gallery:trig_strike_the_sentinel
execute as @e[tag=dw_asm_sentinel_hit] run data remove entity @s attack
assert score #party dw.s_sentinel_hits matches 3
assert score #asm_sentinel_base dw.sys matches 2
assert score #asm_sentinel_clip dw.sys matches 2
function gallery:asm_despawn_sentinel
scoreboard players set #party dw.f_sentinel_sunk 0
scoreboard players set #trig_strike_the_sentinel dw.sys 0
scoreboard players set #party dw.s_sentinel_hits 0
