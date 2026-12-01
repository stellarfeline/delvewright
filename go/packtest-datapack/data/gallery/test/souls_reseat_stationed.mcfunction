#> The Gallery: a bonfire re-seat returns wave `wave/muster` to its STATIONED state, never to the chase (spec-0016 §1)
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
tag @p add dw_rsst
kill @e[tag=dw_wave_muster]
scoreboard players set #wseat_muster dw.sys 0
scoreboard players set #pn_muster dw.sys 1
function gallery:spawn_muster_party
assert score #wseat_muster dw.sys matches 1
execute at @a[tag=dw_rsst,limit=1] run tp @e[tag=dw_wave_muster] ~ ~ ~
function gallery:wave_brand_muster
function gallery:bonfire_rest_0
execute store result score #n_rsst dw.sys if entity @e[tag=dw_wave_muster]
assert score #n_rsst dw.sys matches 3
execute store result score #b_rsst dw.sys if entity @e[tag=dw_brand_muster]
assert score #b_rsst dw.sys matches 0
execute positioned 15.5 67.0 19.5 store result score #d_rsst dw.sys if entity @e[tag=dw_wave_muster,distance=..2]
assert score #d_rsst dw.sys matches 3
execute store result score #p_rsst dw.sys if entity @e[tag=dw_wave_muster,nbt={Patrolling:1b}]
assert score #p_rsst dw.sys matches 0
function gallery:wave_unbrand_muster
kill @e[tag=dw_wave_muster]
scoreboard players set #wseat_muster dw.sys 0
tag @a[tag=dw_rsst,limit=1] remove dw_rsst
