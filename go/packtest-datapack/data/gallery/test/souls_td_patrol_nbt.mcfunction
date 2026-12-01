#> The Gallery: lane `wave/lane` spawns as a patrol squad, snake_case `patrol_target` and all (spec-0016 §6)
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
kill @e[tag=dw_wave_lane]
function gallery:spawn_lane
execute store result score #n_tdnbt dw.sys if entity @e[tag=dw_wave_lane]
assert score #n_tdnbt dw.sys matches 2
execute store result score #l_tdnbt dw.sys if entity @e[tag=dw_lead_lane,nbt={PatrolLeader:1b}]
assert score #l_tdnbt dw.sys matches 1
execute store result score #p_tdnbt dw.sys if entity @e[tag=dw_wave_lane,nbt={Patrolling:1b}]
assert score #p_tdnbt dw.sys matches 2
execute store result score #t_tdnbt dw.sys if entity @e[tag=dw_wave_lane,nbt={patrol_target:[I;25,67,29]}]
assert score #t_tdnbt dw.sys matches 2
kill @e[tag=dw_wave_lane]
