#> The Gallery: `teleport_17cfe175ebaae483` carries a body out of its volume and leaves the recovery stake's marker standing — a marker is a PLACE, and moving it would move the position its ledger recorded (DW0545)
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
tag @p add dw_fixtest_17cfe175ebaae483
execute positioned 15.5 67 24.5 run kill @e[tag=dw_stk,distance=..1]
execute positioned 15.5 67 24.5 run kill @e[tag=dw_stk_display,distance=..1]
kill @e[tag=dw_fixbody_17cfe175ebaae483]
scoreboard players set @a[tag=dw_fixtest_17cfe175ebaae483,limit=1] dw.kl0_tokens 0
scoreboard players set @a[tag=dw_fixtest_17cfe175ebaae483,limit=1] dw.kl1_tokens 0
scoreboard players set @a[tag=dw_fixtest_17cfe175ebaae483,limit=1] dw.kl0_relics 0
scoreboard players set @a[tag=dw_fixtest_17cfe175ebaae483,limit=1] dw.kl0_toll 0
scoreboard players set @a[tag=dw_fixtest_17cfe175ebaae483,limit=1] dw.kl0_keepsake 0
execute as @a[tag=dw_fixtest_17cfe175ebaae483,limit=1] positioned 15.5 67 24.5 run function gallery:stk_fill_tokens
execute as @a[tag=dw_fixtest_17cfe175ebaae483,limit=1] positioned 15.5 67 24.5 run function gallery:stk_fill_relics
execute as @a[tag=dw_fixtest_17cfe175ebaae483,limit=1] positioned 15.5 67 24.5 run function gallery:stk_fill_toll
execute as @a[tag=dw_fixtest_17cfe175ebaae483,limit=1] positioned 15.5 67 24.5 run function gallery:stk_fill_keepsake
execute store result score #fx_in_17cfe175ebaae483 dw.sys if entity @e[tag=dw_stk,x=13,dx=4,y=65,dy=4,z=23,dz=2]
assert score #fx_in_17cfe175ebaae483 dw.sys matches 1
execute store result score #fx_hw_17cfe175ebaae483 dw.sys if entity @e[tag=dw_stk_display,x=13,dx=4,y=65,dy=4,z=23,dz=2]
assert score #fx_hw_17cfe175ebaae483 dw.sys matches 1
summon minecraft:zombie 15.5 67 24.5 {Tags:["dw_fixbody_17cfe175ebaae483"],NoAI:1b,Silent:1b,PersistenceRequired:1b}
function gallery:teleport_17cfe175ebaae483
execute store result score #fx_body_17cfe175ebaae483 dw.sys if entity @e[tag=dw_fixbody_17cfe175ebaae483,x=13,dx=4,y=65,dy=4,z=23,dz=2]
assert score #fx_body_17cfe175ebaae483 dw.sys matches 0
execute store result score #fx_stay_17cfe175ebaae483 dw.sys if entity @e[tag=dw_stk,x=13,dx=4,y=65,dy=4,z=23,dz=2]
assert score #fx_stay_17cfe175ebaae483 dw.sys matches 1
execute store result score #fx_hwstay_17cfe175ebaae483 dw.sys if entity @e[tag=dw_stk_display,x=13,dx=4,y=65,dy=4,z=23,dz=2]
assert score #fx_hwstay_17cfe175ebaae483 dw.sys matches 1
kill @e[tag=dw_fixbody_17cfe175ebaae483]
kill @e[tag=dw_stk,x=13,dx=4,y=65,dy=4,z=23,dz=2]
kill @e[tag=dw_stk_display,x=13,dx=4,y=65,dy=4,z=23,dz=2]
scoreboard players set @a[tag=dw_fixtest_17cfe175ebaae483,limit=1] dw.kl0_tokens 0
scoreboard players set @a[tag=dw_fixtest_17cfe175ebaae483,limit=1] dw.kl1_tokens 0
scoreboard players set @a[tag=dw_fixtest_17cfe175ebaae483,limit=1] dw.kl0_relics 0
scoreboard players set @a[tag=dw_fixtest_17cfe175ebaae483,limit=1] dw.kl0_toll 0
scoreboard players set @a[tag=dw_fixtest_17cfe175ebaae483,limit=1] dw.kl0_keepsake 0
