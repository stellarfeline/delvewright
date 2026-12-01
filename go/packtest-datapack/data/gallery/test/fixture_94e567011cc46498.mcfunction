#> The Gallery: `teleport_94e567011cc46498` carries a body out of its volume and leaves the recovery stake's marker standing — a marker is a PLACE, and moving it would move the position its ledger recorded (DW0545)
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
tag @p add dw_fixtest_94e567011cc46498
execute positioned 2.5 67 27.5 run kill @e[tag=dw_stk,distance=..1]
execute positioned 2.5 67 27.5 run kill @e[tag=dw_stk_display,distance=..1]
kill @e[tag=dw_fixbody_94e567011cc46498]
scoreboard players set @a[tag=dw_fixtest_94e567011cc46498,limit=1] dw.kl0_tokens 0
scoreboard players set @a[tag=dw_fixtest_94e567011cc46498,limit=1] dw.kl1_tokens 0
scoreboard players set @a[tag=dw_fixtest_94e567011cc46498,limit=1] dw.kl0_relics 0
scoreboard players set @a[tag=dw_fixtest_94e567011cc46498,limit=1] dw.kl0_toll 0
scoreboard players set @a[tag=dw_fixtest_94e567011cc46498,limit=1] dw.kl0_keepsake 0
execute as @a[tag=dw_fixtest_94e567011cc46498,limit=1] positioned 2.5 67 27.5 run function gallery:stk_fill_tokens
execute as @a[tag=dw_fixtest_94e567011cc46498,limit=1] positioned 2.5 67 27.5 run function gallery:stk_fill_relics
execute as @a[tag=dw_fixtest_94e567011cc46498,limit=1] positioned 2.5 67 27.5 run function gallery:stk_fill_toll
execute as @a[tag=dw_fixtest_94e567011cc46498,limit=1] positioned 2.5 67 27.5 run function gallery:stk_fill_keepsake
execute store result score #fx_in_94e567011cc46498 dw.sys if entity @e[tag=dw_stk,x=1,dx=2,y=66,dy=2,z=26,dz=2]
assert score #fx_in_94e567011cc46498 dw.sys matches 1
execute store result score #fx_hw_94e567011cc46498 dw.sys if entity @e[tag=dw_stk_display,x=1,dx=2,y=66,dy=2,z=26,dz=2]
assert score #fx_hw_94e567011cc46498 dw.sys matches 1
summon minecraft:zombie 2.5 67 27.5 {Tags:["dw_fixbody_94e567011cc46498"],NoAI:1b,Silent:1b,PersistenceRequired:1b}
function gallery:teleport_94e567011cc46498
execute store result score #fx_body_94e567011cc46498 dw.sys if entity @e[tag=dw_fixbody_94e567011cc46498,x=1,dx=2,y=66,dy=2,z=26,dz=2]
assert score #fx_body_94e567011cc46498 dw.sys matches 0
execute store result score #fx_stay_94e567011cc46498 dw.sys if entity @e[tag=dw_stk,x=1,dx=2,y=66,dy=2,z=26,dz=2]
assert score #fx_stay_94e567011cc46498 dw.sys matches 1
execute store result score #fx_hwstay_94e567011cc46498 dw.sys if entity @e[tag=dw_stk_display,x=1,dx=2,y=66,dy=2,z=26,dz=2]
assert score #fx_hwstay_94e567011cc46498 dw.sys matches 1
kill @e[tag=dw_fixbody_94e567011cc46498]
kill @e[tag=dw_stk,x=1,dx=2,y=66,dy=2,z=26,dz=2]
kill @e[tag=dw_stk_display,x=1,dx=2,y=66,dy=2,z=26,dz=2]
scoreboard players set @a[tag=dw_fixtest_94e567011cc46498,limit=1] dw.kl0_tokens 0
scoreboard players set @a[tag=dw_fixtest_94e567011cc46498,limit=1] dw.kl1_tokens 0
scoreboard players set @a[tag=dw_fixtest_94e567011cc46498,limit=1] dw.kl0_relics 0
scoreboard players set @a[tag=dw_fixtest_94e567011cc46498,limit=1] dw.kl0_toll 0
scoreboard players set @a[tag=dw_fixtest_94e567011cc46498,limit=1] dw.kl0_keepsake 0
