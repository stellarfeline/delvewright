#> The Gallery: `teleport_3bdd9629936873ea` carries a body out of its volume and leaves the recovery stake's marker standing — a marker is a PLACE, and moving it would move the position its ledger recorded (DW0545)
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
tag @p add dw_fixtest_3bdd9629936873ea
execute positioned 9.5 69 21.5 run kill @e[tag=dw_stk,distance=..1]
execute positioned 9.5 69 21.5 run kill @e[tag=dw_stk_display,distance=..1]
kill @e[tag=dw_fixbody_3bdd9629936873ea]
scoreboard players set @a[tag=dw_fixtest_3bdd9629936873ea,limit=1] dw.kl0_tokens 0
scoreboard players set @a[tag=dw_fixtest_3bdd9629936873ea,limit=1] dw.kl1_tokens 0
scoreboard players set @a[tag=dw_fixtest_3bdd9629936873ea,limit=1] dw.kl0_relics 0
scoreboard players set @a[tag=dw_fixtest_3bdd9629936873ea,limit=1] dw.kl0_toll 0
scoreboard players set @a[tag=dw_fixtest_3bdd9629936873ea,limit=1] dw.kl0_keepsake 0
execute as @a[tag=dw_fixtest_3bdd9629936873ea,limit=1] positioned 9.5 69 21.5 run function gallery:stk_fill_tokens
execute as @a[tag=dw_fixtest_3bdd9629936873ea,limit=1] positioned 9.5 69 21.5 run function gallery:stk_fill_relics
execute as @a[tag=dw_fixtest_3bdd9629936873ea,limit=1] positioned 9.5 69 21.5 run function gallery:stk_fill_toll
execute as @a[tag=dw_fixtest_3bdd9629936873ea,limit=1] positioned 9.5 69 21.5 run function gallery:stk_fill_keepsake
execute store result score #fx_in_3bdd9629936873ea dw.sys if entity @e[tag=dw_stk,x=8,dx=2,y=68,dy=2,z=20,dz=2]
assert score #fx_in_3bdd9629936873ea dw.sys matches 1
execute store result score #fx_hw_3bdd9629936873ea dw.sys if entity @e[tag=dw_stk_display,x=8,dx=2,y=68,dy=2,z=20,dz=2]
assert score #fx_hw_3bdd9629936873ea dw.sys matches 1
summon minecraft:zombie 9.5 69 21.5 {Tags:["dw_fixbody_3bdd9629936873ea"],NoAI:1b,Silent:1b,PersistenceRequired:1b}
function gallery:teleport_3bdd9629936873ea
execute store result score #fx_body_3bdd9629936873ea dw.sys if entity @e[tag=dw_fixbody_3bdd9629936873ea,x=8,dx=2,y=68,dy=2,z=20,dz=2]
assert score #fx_body_3bdd9629936873ea dw.sys matches 0
execute store result score #fx_stay_3bdd9629936873ea dw.sys if entity @e[tag=dw_stk,x=8,dx=2,y=68,dy=2,z=20,dz=2]
assert score #fx_stay_3bdd9629936873ea dw.sys matches 1
execute store result score #fx_hwstay_3bdd9629936873ea dw.sys if entity @e[tag=dw_stk_display,x=8,dx=2,y=68,dy=2,z=20,dz=2]
assert score #fx_hwstay_3bdd9629936873ea dw.sys matches 1
kill @e[tag=dw_fixbody_3bdd9629936873ea]
kill @e[tag=dw_stk,x=8,dx=2,y=68,dy=2,z=20,dz=2]
kill @e[tag=dw_stk_display,x=8,dx=2,y=68,dy=2,z=20,dz=2]
scoreboard players set @a[tag=dw_fixtest_3bdd9629936873ea,limit=1] dw.kl0_tokens 0
scoreboard players set @a[tag=dw_fixtest_3bdd9629936873ea,limit=1] dw.kl1_tokens 0
scoreboard players set @a[tag=dw_fixtest_3bdd9629936873ea,limit=1] dw.kl0_relics 0
scoreboard players set @a[tag=dw_fixtest_3bdd9629936873ea,limit=1] dw.kl0_toll 0
scoreboard players set @a[tag=dw_fixtest_3bdd9629936873ea,limit=1] dw.kl0_keepsake 0
