function gallery:atmosphere_bootstrap
setblock 10 69 14 minecraft:lantern[hanging=true]
setblock 11 71 13 minecraft:lantern[hanging=false]
setblock 1 72 14 minecraft:lantern[hanging=true]
setblock 1 72 16 minecraft:lantern[hanging=true]
setblock 18 72 6 minecraft:lantern[hanging=true]
setblock 20 69 14 minecraft:lantern[hanging=true]
setblock 18 72 12 minecraft:lantern[hanging=true]
setblock 3 69 26 minecraft:lantern[hanging=true]
setblock 3 69 27 minecraft:lantern[hanging=true]
setblock 2 69 26 minecraft:lantern[hanging=true]
setblock 6 72 24 minecraft:lantern[hanging=true]
setblock 12 72 24 minecraft:lantern[hanging=true]
setblock 17 67 20 minecraft:lantern[hanging=true]
setblock 6 72 1 minecraft:lantern[hanging=true]
setblock 12 72 1 minecraft:lantern[hanging=true]
setblock 18 72 1 minecraft:lantern[hanging=true]
setblock 25 69 14 minecraft:lantern[hanging=true]
setblock 22 72 14 minecraft:lantern[hanging=true]
setblock 5 72 18 minecraft:lantern[hanging=true]
setblock 1 69 26 minecraft:lantern[hanging=true]
setblock 1 69 27 minecraft:lantern[hanging=true]
setblock 1 69 28 minecraft:lantern[hanging=true]
setblock 2 69 28 minecraft:lantern[hanging=true]
setblock 3 69 28 minecraft:lantern[hanging=true]
setblock 1 72 24 minecraft:lantern[hanging=true]
setblock 21 72 24 minecraft:lantern[hanging=true]
setblock 3 69 29 minecraft:lantern[hanging=true]
setblock 6 72 29 minecraft:lantern[hanging=true]
setblock 12 72 29 minecraft:lantern[hanging=true]
setblock 18 72 29 minecraft:lantern[hanging=true]
setblock 24 72 29 minecraft:lantern[hanging=true]
setblock 12 72 5 minecraft:lantern[hanging=true]
setblock 4 72 13 minecraft:lantern[hanging=true]
setblock 8 71 14 minecraft:lantern[hanging=false]
setblock 16 72 14 minecraft:lantern[hanging=true]
setblock 29 72 14 minecraft:lantern[hanging=true]
setblock 29 68 25 minecraft:lantern[hanging=false]
summon minecraft:mannequin 10.5 67.0 5.5 {profile:{texture:"delvewright:npc/gallery/curator",model:"slim"},hidden_layers:["cape"],immovable:1b,pose:"standing",Invulnerable:1b,Silent:1b,Rotation:[180f,0f],description:{fallback:"The Curator",translate:"delve.gallery.npc.curator.name"},Tags:["dw_npc","dw_npc_curator","dw_watch"]}
summon minecraft:interaction 10.5 67.0 5.5 {width:1.0f,height:2.0f,response:1b,Invulnerable:1b,Tags:["dw_borne","dw_npc_curator"]}
summon minecraft:villager 20.5 67.0 5.5 {NoAI:1b,Invulnerable:1b,Silent:1b,PersistenceRequired:1b,NoGravity:1b,Rotation:[180f,0f],Tags:["dw_npc","dw_npc_warden","dw_watch"],CustomName:{fallback:"The Warden",translate:"delve.gallery.npc.warden.name"},CustomNameVisible:1b,VillagerData:{profession:"minecraft:none",type:"minecraft:plains",level:1}}
summon minecraft:interaction 20.5 67.0 5.5 {width:1.0f,height:2.0f,response:1b,Invulnerable:1b,Tags:["dw_borne","dw_npc_warden","dw_trig_skip_the_label"]}
summon minecraft:villager 23.5 67.0 9.5 {NoAI:1b,Invulnerable:1b,Silent:1b,PersistenceRequired:1b,NoGravity:1b,Rotation:[90f,0f],Tags:["dw_npc","dw_npc_factor","dw_watch"],CustomName:{fallback:"The Factor",translate:"delve.gallery.npc.factor.name"},CustomNameVisible:1b,VillagerData:{profession:"minecraft:cartographer",type:"minecraft:savanna",level:1}}
summon minecraft:interaction 23.5 67.0 9.5 {width:1.0f,height:2.0f,response:1b,Invulnerable:1b,Tags:["dw_borne","dw_npc_factor"]}
summon minecraft:husk 13.5 67.0 1.5 {NoAI:1b,Invulnerable:1b,Silent:1b,PersistenceRequired:1b,NoGravity:1b,Rotation:[0f,0f],Tags:["dw_npc","dw_npc_copyist"],CustomName:{fallback:"The Copyist",translate:"delve.gallery.npc.copyist.name"},CustomNameVisible:1b}
summon minecraft:interaction 13.5 67.0 1.5 {width:1.0f,height:2.0f,response:1b,Invulnerable:1b,Tags:["dw_borne","dw_npc_copyist","dw_trig_dw_answer_npc_copyist_struck"]}
summon minecraft:cat 521.5 65.0 161.5 {NoAI:1b,Invulnerable:1b,Silent:1b,PersistenceRequired:1b,NoGravity:1b,Rotation:[90f,0f],Tags:["dw_npc","dw_npc_groom","dw_watch"],CustomName:{fallback:"The Groom",translate:"delve.gallery.npc.groom.name"},CustomNameVisible:1b,CollarColor:11b,variant:"minecraft:tabby"}
summon minecraft:interaction 521.5 65.0 161.5 {width:1.0f,height:2.0f,response:1b,Invulnerable:1b,Tags:["dw_borne","dw_npc_groom"]}
setworldspawn 15 67 2
data modify storage dw:cp pos set value [15, 67, 2]
data modify storage dw:region bounds set value {min:[-16,56,-16],max:[538,1024,222]}
schedule function gallery:boundary_tick 20t
setblock 12 67 9 minecraft:target
schedule function gallery:census_tick 10t replace
schedule function gallery:night_vision_tick 20t
setblock 15 67 9 minecraft:stone_button[face=floor,facing=north]
setblock 20 67 9 minecraft:bell[attachment=floor,facing=south]
setblock 27 67 26 minecraft:spruce_door[facing=north,half=lower,hinge=left,open=false]
setblock 27 68 26 minecraft:spruce_door[facing=north,half=upper,hinge=left,open=false]
setblock 29 67 22 minecraft:chest[facing=west]
setblock 521 65 150 minecraft:lever[face=wall,facing=west,powered=false]
setblock 14 67 9 minecraft:stone_button[face=floor,facing=north]
setblock 7 67 9 minecraft:smooth_stone_slab[type=bottom]
setblock 13 69 21 minecraft:lever[face=floor,facing=north]
setblock 2 68 29 minecraft:lever[face=floor,facing=north]
setblock 23 67 1 minecraft:oak_button[face=floor,facing=south]
setblock 21 67 1 minecraft:stone_button[face=floor,facing=south]
setblock 19 67 1 minecraft:lever[face=floor,facing=south]
setblock 17 67 1 minecraft:lever[face=floor,facing=north,powered=false]
setblock 5 67 26 minecraft:oak_button[face=floor,facing=west]
setblock 14 67 27 minecraft:stone_button[face=floor,facing=north]
setblock 5 67 9 minecraft:campfire[facing=north,lit=true,signal_fire=false,waterlogged=false]
setblock 26 67 9 minecraft:oak_button[face=floor,facing=north]
setblock 13 67 27 minecraft:lever[face=floor,facing=north,powered=false]
setblock 12 67 27 minecraft:stone_button[face=floor,facing=north]
execute unless entity @e[tag=dw_i_open_the_bay_door] run summon minecraft:interaction 27.5 66.99 26.5 {width:1.02f,height:2.02f,response:1b,Invulnerable:1b,Tags:["dw_fixture","dw_i_open_the_bay_door","dw_trig_dw_answer_obj_open_the_bay_door_not_yet"]}
execute unless entity @e[tag=dw_i_lift_the_lid] run summon minecraft:interaction 29.5 66.99 22.5 {width:0.895f,height:0.895f,response:1b,Invulnerable:1b,Tags:["dw_fixture","dw_i_lift_the_lid","dw_trig_dw_answer_obj_lift_the_lid_not_yet","dw_trig_dw_answer_obj_lift_the_lid_done"]}
execute unless entity @e[tag=dw_i_lay_the_toll] run function gallery:area_obj_lay_the_toll
execute unless entity @e[tag=dw_i_row_the_basin] run summon minecraft:interaction 521.8125 65.24 150.5 {width:0.395f,height:0.52f,response:1b,Invulnerable:1b,Tags:["dw_fixture","dw_i_row_the_basin","dw_trig_dw_answer_obj_row_the_basin_not_yet","dw_trig_dw_answer_obj_row_the_basin_done"]}
execute unless entity @e[tag=dw_trig_strike_the_hearth] run summon minecraft:interaction 7.5 66.99 9.5 {width:1.02f,height:0.52f,response:1b,Invulnerable:1b,Tags:["dw_fixture","dw_trig_strike_the_hearth","dw_trig_warm_at_the_hearth","dw_trig_dw_answer_trig_strike_the_hearth_not_yet","dw_trig_dw_answer_trig_strike_the_hearth_done"]}
execute unless entity @e[tag=dw_trig_ferry_tiller] run summon minecraft:interaction 13.5 68.99 21.5 {width:0.52f,height:0.395f,response:1b,Invulnerable:1b,Tags:["dw_fixture","dw_trig_ferry_tiller","dw_trig_dw_answer_trig_ferry_tiller_not_yet"]}
execute unless entity @e[tag=dw_trig_cabin_tiller] run summon minecraft:interaction 2.5 67.99 29.5 {width:0.52f,height:0.395f,response:1b,Invulnerable:1b,Tags:["dw_fixture","dw_trig_cabin_tiller","dw_trig_dw_answer_trig_cabin_tiller_not_yet"]}
execute unless entity @e[tag=dw_trig_pull_the_sluice] run summon minecraft:interaction 17.5 66.99 1.5 {width:0.52f,height:0.395f,response:1b,Invulnerable:1b,Tags:["dw_fixture","dw_trig_pull_the_sluice","dw_trig_dw_answer_trig_pull_the_sluice_not_yet","dw_trig_dw_answer_trig_pull_the_sluice_done"]}
execute unless entity @e[tag=dw_bonfire_0] run summon minecraft:interaction 5.5 66.99 9.5 {width:1.02f,height:0.4575f,response:1b,Invulnerable:1b,Tags:["dw_fixture","dw_bonfire_0","dw_trig_dw_answer_bf_0_not_yet"]}
item replace block 15 67 30 container.0 with minecraft:arrow 1
function gallery:trap_gate_init
function gallery:holder_map_frame
function gallery:holder_sword_stand
function gallery:holder_seal_frame
function gallery:holder_second_seal_frame
function gallery:holder_at_10_68_1
item replace block 16 67 27 container.0 with minecraft:iron_pickaxe[custom_name={"fallback":"Case Key","italic":false,"translate":"delve.gallery.loot.pedestal-case.item.0.name"},enchantments={"minecraft:unbreaking":2},rarity="rare"] 1
item replace block 16 67 27 container.1 with minecraft:emerald 4
item replace block 28 74 5 container.0 with minecraft:glass_bottle 1
data merge block 12 72 9 {front_text:{color:"black",has_glowing_text:0b,messages:[{fallback:"The Gallery",translate:"delve.gallery.sign.hall.front.0"},"","",""]},back_text:{color:"black",has_glowing_text:0b,messages:[{fallback:"Way to the",translate:"delve.gallery.sign.hall.back.0"},{fallback:"far hall",translate:"delve.gallery.sign.hall.back.1"},"",""]}}
execute unless entity @e[tag=dw_gate_shortcut_door] run function gallery:seal_arm_shortcut_door
schedule function gallery:tgate_open_side_door 10t
schedule function gallery:tgate_open_mid_door 20t
schedule function gallery:tgate_open_inner_door 30t
scoreboard players set #pulse_the_heart dw.sys 0
scoreboard players set #pulse_the_heart_racing dw.sys 0
function gallery:pulse_the_drip
function gallery:vehicle_seat_race_pig
schedule function gallery:vehicle_reseat_race_pig 100t replace
function gallery:vehicle_seat_yard_skiff
schedule function gallery:vehicle_reseat_yard_skiff 100t replace
function gallery:vehicle_seat_yard_mare
schedule function gallery:vehicle_reseat_yard_mare 100t replace
function gallery:vehicle_seat_yard_jenny
schedule function gallery:vehicle_reseat_yard_jenny 100t replace
function gallery:vehicle_seat_usher_pig
schedule function gallery:vehicle_reseat_usher_pig 100t replace
scoreboard players set #placed dw.sys 1
