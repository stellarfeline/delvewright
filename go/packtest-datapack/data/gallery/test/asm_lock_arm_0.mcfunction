#> The Gallery: assembly `assembly/arm`'s strike step 0 turns to the cell it locks onto and takes the pose it was proved with there (spec-0094)
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
kill @e[tag=dw_asm_arm]
scoreboard players set #asm_arm_live dw.sys 0
function gallery:asm_spawn_arm
data modify storage dw:asm arm.l0 set value 0
data modify storage dw:asm arm.l1 set value 0
data modify storage dw:asm arm.l2 set value 0
function gallery:asm_lockat_arm_0 with storage dw:asm arm
execute store result score #asmq_arm dw.sys run data get storage dw:asm arm.q
assert score #asmq_arm dw.sys matches 0
execute store result score #asmy_arm dw.sys run data get entity @e[tag=dw_asm_arm_root,limit=1] Rotation[0] 10
assert score #asmy_arm dw.sys matches -338..-336
data modify storage dw:asm arm.l0 set value 0
data modify storage dw:asm arm.l1 set value 0
data modify storage dw:asm arm.l2 set value 4
function gallery:asm_lockat_arm_0 with storage dw:asm arm
execute store result score #asmq_arm dw.sys run data get storage dw:asm arm.q
assert score #asmq_arm dw.sys matches 4
execute store result score #asmy_arm dw.sys run data get entity @e[tag=dw_asm_arm_root,limit=1] Rotation[0] 10
assert score #asmy_arm dw.sys matches 335..337
function gallery:asm_despawn_arm
