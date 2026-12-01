#> The Gallery: assembly `assembly/sentinel` spawns its root, 4 part(s) riding it and its hitbox, and leaves nothing behind when it despawns (spec-0082)
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
kill @e[tag=dw_asm_sentinel]
scoreboard players set #asm_sentinel_live dw.sys 0
function gallery:asm_spawn_sentinel
scoreboard players set #asmn_sentinel dw.sys 0
execute as @e[tag=dw_asm_sentinel_root,limit=1] on passengers run scoreboard players add #asmn_sentinel dw.sys 1
assert score #asmn_sentinel dw.sys matches 4
execute store result score #asmh_sentinel dw.sys if entity @e[type=minecraft:interaction,tag=dw_asm_sentinel_hit]
assert score #asmh_sentinel dw.sys matches 1
function gallery:asm_despawn_sentinel
execute store result score #asme_sentinel dw.sys if entity @e[tag=dw_asm_sentinel]
assert score #asme_sentinel dw.sys matches 0
