#> The Gallery: assembly `assembly/arm` spawns its root, 2 part(s) riding it and its hitbox, and leaves nothing behind when it despawns (spec-0082)
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
kill @e[tag=dw_asm_arm]
scoreboard players set #asm_arm_live dw.sys 0
function gallery:asm_spawn_arm
scoreboard players set #asmn_arm dw.sys 0
execute as @e[tag=dw_asm_arm_root,limit=1] on passengers run scoreboard players add #asmn_arm dw.sys 1
assert score #asmn_arm dw.sys matches 2
execute store result score #asmh_arm dw.sys if entity @e[type=minecraft:interaction,tag=dw_asm_arm_hit]
assert score #asmh_arm dw.sys matches 0
function gallery:asm_despawn_arm
execute store result score #asme_arm dw.sys if entity @e[tag=dw_asm_arm]
assert score #asme_arm dw.sys matches 0
