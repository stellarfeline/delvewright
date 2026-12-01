scoreboard players set #party dw.x_climb_the_loft 1
scoreboard players set #party dw.os_climb_the_loft 1
tellraw @a {"color":"dark_gray","text":"[dw:expired gallery obj/climb-the-loft]"}
tellraw @a {"color":"red","fallback":"Objective expired: %s","translate":"delve.gallery.delvewright.ui.limit.expired","with":[{"color":"white","fallback":"Climb to the mezzanine","translate":"delve.gallery.obj.far-hall.climb-the-loft.title"}]}
execute as @a at @s run playsound minecraft:block.note_block.bass player @s
schedule clear gallery:limit_tick_o_climb_the_loft
bossbar remove gallery:limit_climb_the_loft
tellraw @a {"fallback":"Above you the mezzanine's lamps go out one by one; the loft is shut for the night.","translate":"delve.gallery.fx.far-hall.ox.climb-the-loft.0.narrate"}
scoreboard players set #party dw.f_loft_went_dark 1
execute as @e[tag=dw_wave_lane] run data merge entity @s {drop_chances:{mainhand:0.0f,offhand:0.0f,head:0.0f,chest:0.0f,legs:0.0f,feet:0.0f,body:0.0f,saddle:0.0f},DeathLootTable:"minecraft:empty"}
execute if entity @e[tag=dw_wave_lane] run schedule function gallery:unseen_sweep 5t replace
execute as @e[tag=dw_wave_lane] on passengers run ride @s dismount
execute as @e[tag=dw_wave_lane] at @s run tp @s ~ -128 ~
execute as @e[tag=dw_wave_lane] run data merge entity @s {Tags:["dw_unseen"],NoGravity:1b,NoAI:1b,Silent:1b}
scoreboard players set #jr_climb_the_loft.2 dw.guide 1
scoreboard players add #epoch dw.guide 1
function gallery:count/mark
execute as @a at @s run function gallery:count/cheer
execute as @e[tag=dw_actor_hall_usher] at @s run function gallery:count/bow
function gallery:check_q_far_hall
