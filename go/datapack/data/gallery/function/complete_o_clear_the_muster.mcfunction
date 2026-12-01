execute if score #party dw.o_clear_the_muster matches 1 run return 0
scoreboard players set #party dw.o_clear_the_muster 1
tellraw @a {"color":"dark_gray","text":"[dw:complete gallery obj/clear-the-muster]"}
tellraw @a {"color":"green","fallback":"Objective complete: %s","translate":"delve.gallery.delvewright.ui.objective.complete","with":[{"color":"white","fallback":"Clear the muster","translate":"delve.gallery.obj.far-hall.clear-the-muster.title"}]}
execute as @a at @s run playsound minecraft:entity.experience_orb.pickup player @s
function gallery:hl_off_o_clear_the_muster
execute if score #party dw.f_hall_open matches 1 unless score #party dw.f_hall_sealed matches 1 if score #party dw.s_labels_read matches ..9 run scoreboard players set #party dw.f_muster_cleared 1
execute if score #party dw.f_hall_open matches 1 unless score #party dw.f_hall_sealed matches 1 run function gallery:spawn_actor_hall_moth
execute if score #party dw.f_hall_open matches 1 unless score #party dw.f_hall_sealed matches 1 run function gallery:unleash_hall_moth
execute if score #party dw.f_hall_open matches 1 unless score #party dw.f_hall_sealed matches 1 run function gallery:ma_standard_bearer_vantage_o2_0_0_be838ec426d9fc27b
execute if score #party dw.f_hall_open matches 1 unless score #party dw.f_hall_sealed matches 1 if score #party dw.s_labels_read matches ..9 run fill 23 66 20 27 68 24 minecraft:polished_andesite
execute if score #party dw.f_hall_open matches 1 unless score #party dw.f_hall_sealed matches 1 if score #party dw.s_labels_read matches ..9 run fill 3 66 20 7 68 24 minecraft:air
execute if score #party dw.f_hall_open matches 1 unless score #party dw.f_hall_sealed matches 1 if score #party dw.s_labels_read matches ..9 as @a[x=10,dx=10,y=64,dy=6,z=14,dz=10,tag=!dw_cutscene] run damage @s 2 minecraft:magic
execute if score #party dw.f_hall_open matches 1 unless score #party dw.f_hall_sealed matches 1 if score #party dw.s_labels_read matches ..9 run effect clear @a[x=10,dx=10,y=64,dy=6,z=14,dz=10] minecraft:night_vision
execute if score #party dw.f_hall_open matches 1 unless score #party dw.f_hall_sealed matches 1 if score #party dw.s_labels_read matches ..9 run scoreboard players set #party dw.s_labels_read 0
execute if score #party dw.f_hall_open matches 1 unless score #party dw.f_hall_sealed matches 1 if entity @e[tag=dw_actor_standard_bearer] run schedule function gallery:unseen_sweep 5t replace
execute if score #party dw.f_hall_open matches 1 unless score #party dw.f_hall_sealed matches 1 as @e[tag=dw_actor_standard_bearer] on passengers run ride @s dismount
execute if score #party dw.f_hall_open matches 1 unless score #party dw.f_hall_sealed matches 1 as @e[tag=dw_actor_standard_bearer] at @s run tp @s ~ -128 ~
execute if score #party dw.f_hall_open matches 1 unless score #party dw.f_hall_sealed matches 1 as @e[tag=dw_actor_standard_bearer] run data merge entity @s {Tags:["dw_unseen"],NoGravity:1b,NoAI:1b,Silent:1b}
execute if score #party dw.s_labels_read matches ..9 run function gallery:despawn_npc_factor
execute if score #party dw.f_hall_open matches 1 unless score #party dw.f_hall_sealed matches 1 if score #party dw.s_labels_read matches ..9 run fill 4 67 15 5 69 15 minecraft:iron_bars
execute if score #party dw.f_hall_open matches 1 unless score #party dw.f_hall_sealed matches 1 if score #party dw.s_labels_read matches ..9 run scoreboard players set #gseal_gate_main dw.sys 1
execute if score #party dw.f_hall_open matches 1 unless score #party dw.f_hall_sealed matches 1 if score #party dw.s_labels_read matches ..9 run scoreboard players set #gsealed_gate_main dw.sys 1
execute if score #party dw.f_hall_open matches 1 unless score #party dw.f_hall_sealed matches 1 if score #party dw.s_labels_read matches ..9 unless entity @e[tag=dw_gate_gate_main] run function gallery:seal_arm_gate_main
execute if score #party dw.f_hall_open matches 1 unless score #party dw.f_hall_sealed matches 1 if score #party dw.s_labels_read matches ..9 run function gallery:collapse_2c76c406de656a5d
execute if score #party dw.f_hall_open matches 1 unless score #party dw.f_hall_sealed matches 1 if score #party dw.s_labels_read matches ..9 run function gallery:volley_65bdb04604dd0f7f
tellraw @a {"fallback":"Keep out of the light until the march has passed.","translate":"delve.gallery.fx.far-hall.oc.clear-the-muster.14.narrate"}
function gallery:stealth_begin_1
scoreboard players set #stealth dw.sys 0
execute if score #party dw.f_hall_open matches 1 unless score #party dw.f_hall_sealed matches 1 if score #party dw.s_labels_read matches ..9 run function gallery:cs_plinth_4_2_bca46816_then_a8fe46ab
execute if score #party dw.f_hall_open matches 1 unless score #party dw.f_hall_sealed matches 1 if score #party dw.s_labels_read matches ..9 run function gallery:cs_muster_3_2_5f56023b_absent
execute if score #party dw.f_hall_open matches 1 unless score #party dw.f_hall_sealed matches 1 if score #party dw.s_labels_read matches ..9 as @a[x=13,dx=4,y=65,dy=4,z=22,dz=4,tag=!dw_cutscene] run damage @s 1 minecraft:drown
execute if score #party dw.f_hall_open matches 1 unless score #party dw.f_hall_sealed matches 1 if score #party dw.s_labels_read matches ..9 as @a[x=13,dx=4,y=65,dy=4,z=22,dz=4,tag=!dw_cutscene] run damage @s 1 minecraft:on_fire
execute if score #party dw.f_hall_open matches 1 unless score #party dw.f_hall_sealed matches 1 if score #party dw.s_labels_read matches ..9 as @a[x=13,dx=4,y=65,dy=4,z=22,dz=4,tag=!dw_cutscene] run damage @s 1 minecraft:freeze
execute if score #party dw.f_hall_open matches 1 unless score #party dw.f_hall_sealed matches 1 if score #party dw.s_labels_read matches ..9 as @a[x=13,dx=4,y=65,dy=4,z=22,dz=4,tag=!dw_cutscene] run damage @s 1 minecraft:generic
execute if score #party dw.f_hall_open matches 1 unless score #party dw.f_hall_sealed matches 1 if score #party dw.s_labels_read matches ..9 as @a[x=13,dx=4,y=65,dy=4,z=22,dz=4,tag=!dw_cutscene] run damage @s 1 minecraft:wither
execute if score #party dw.f_hall_open matches 1 unless score #party dw.f_hall_sealed matches 1 if score #party dw.s_labels_read matches ..9 as @a[x=13,dx=4,y=65,dy=4,z=22,dz=4,tag=!dw_cutscene] run damage @s 1 minecraft:lightning_bolt
function gallery:ma_rafter_spider_pocket
kill @e[tag=dw_actor_rafter_spider]
execute if score #party dw.f_hall_open matches 1 unless score #party dw.f_hall_sealed matches 1 if score #party dw.s_labels_read matches ..9 run time set 108782
execute if score #party dw.f_hall_open matches 1 unless score #party dw.f_hall_sealed matches 1 if score #party dw.s_labels_read matches ..9 run time set 102000
execute if score #party dw.f_hall_open matches 1 unless score #party dw.f_hall_sealed matches 1 if score #party dw.s_labels_read matches ..9 run time set 133047
execute if score #party dw.f_hall_open matches 1 unless score #party dw.f_hall_sealed matches 1 if score #party dw.s_labels_read matches ..9 run weather thunder
execute if score #party dw.f_hall_open matches 1 unless score #party dw.f_hall_sealed matches 1 if score #party dw.s_labels_read matches ..9 as @a at @s run playsound minecraft:entity.wither.spawn music @s
execute if score #party dw.f_hall_open matches 1 unless score #party dw.f_hall_sealed matches 1 if score #party dw.s_labels_read matches ..9 run scoreboard players add @s dw.s_relics 1
execute if score #party dw.f_hall_open matches 1 unless score #party dw.f_hall_sealed matches 1 if score #party dw.s_labels_read matches ..9 run scoreboard players add @s dw.s_toll 1
execute if score #party dw.f_hall_open matches 1 unless score #party dw.f_hall_sealed matches 1 if score #party dw.s_labels_read matches ..9 run scoreboard players add @s dw.s_keepsake 1
execute if score #party dw.f_hall_open matches 1 unless score #party dw.f_hall_sealed matches 1 run function gallery:mv_marshal_pocket_be838ec426d9fc27b
execute if score #party dw.f_hall_open matches 1 unless score #party dw.f_hall_sealed matches 1 run function gallery:despawn_npc_marshal
function gallery:asm_despawn_arm
execute if score #party dw.f_hall_open matches 1 unless score #party dw.f_hall_sealed matches 1 run spawnpoint @a 15 67 19
execute if score #party dw.f_hall_open matches 1 unless score #party dw.f_hall_sealed matches 1 run data modify storage dw:cp pos set value [15, 67, 19]
execute if score #party dw.f_hall_open matches 1 unless score #party dw.f_hall_sealed matches 1 run scoreboard players set #cp dw.sys 2
tag @s add dw_damage_by
execute as @e[tag=dw_actor_hall_moth] run damage @s 1 minecraft:generic by @a[tag=dw_damage_by,limit=1]
tag @s remove dw_damage_by
function gallery:race_the_march_start
function gallery:check_q_far_hall
