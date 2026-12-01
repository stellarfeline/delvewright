scoreboard players reset @s dw.note
execute store result storage gallery:note x int 1 run data get entity @s Pos[0]
execute store result storage gallery:note y int 1 run data get entity @s Pos[1]
execute store result storage gallery:note z int 1 run data get entity @s Pos[2]
data modify storage gallery:note area set value "none"
execute if entity @s[x=0,dx=30,y=64,dy=13,z=0,dz=30] run data modify storage gallery:note area set value "area/hall"
execute if entity @s[x=256,dx=6,y=64,dy=7,z=0,dz=20] run data modify storage gallery:note area set value "area/annex"
execute if entity @s[x=512,dx=10,y=64,dy=6,z=0,dz=206] run data modify storage gallery:note area set value "area/long-hall"
data modify storage gallery:note npc set value "none"
execute positioned as @s as @e[tag=dw_npc,sort=nearest,limit=1] if entity @s[tag=dw_npc_curator] run data modify storage gallery:note npc set value "npc/curator"
execute positioned as @s as @e[tag=dw_npc,sort=nearest,limit=1] if entity @s[tag=dw_npc_warden] run data modify storage gallery:note npc set value "npc/warden"
execute positioned as @s as @e[tag=dw_npc,sort=nearest,limit=1] if entity @s[tag=dw_npc_factor] run data modify storage gallery:note npc set value "npc/factor"
execute positioned as @s as @e[tag=dw_npc,sort=nearest,limit=1] if entity @s[tag=dw_npc_marshal] run data modify storage gallery:note npc set value "npc/marshal"
execute positioned as @s as @e[tag=dw_npc,sort=nearest,limit=1] if entity @s[tag=dw_npc_copyist] run data modify storage gallery:note npc set value "npc/copyist"
execute positioned as @s as @e[tag=dw_npc,sort=nearest,limit=1] if entity @s[tag=dw_npc_groom] run data modify storage gallery:note npc set value "npc/groom"
execute store result storage gallery:note o_hear_the_curator int 1 run scoreboard players get #party dw.o_hear_the_curator
execute store result storage gallery:note o_press_the_case int 1 run scoreboard players get #party dw.o_press_the_case
execute store result storage gallery:note o_take_the_emeralds int 1 run scoreboard players get #party dw.o_take_the_emeralds
execute store result storage gallery:note o_reach_the_counter int 1 run scoreboard players get #party dw.o_reach_the_counter
execute store result storage gallery:note o_lay_an_emerald int 1 run scoreboard players get #party dw.o_lay_an_emerald
execute store result storage gallery:note o_take_the_seal int 1 run scoreboard players get #party dw.o_take_the_seal
execute store result storage gallery:note o_take_the_second_seal int 1 run scoreboard players get #party dw.o_take_the_second_seal
execute store result storage gallery:note o_raise_the_seal int 1 run scoreboard players get #party dw.o_raise_the_seal
execute store result storage gallery:note o_answer_the_marshal int 1 run scoreboard players get #party dw.o_answer_the_marshal
execute store result storage gallery:note o_clear_the_muster int 1 run scoreboard players get #party dw.o_clear_the_muster
execute store result storage gallery:note o_take_the_bone int 1 run scoreboard players get #party dw.o_take_the_bone
execute store result storage gallery:note o_climb_the_loft int 1 run scoreboard players get #party dw.o_climb_the_loft
execute store result storage gallery:note o_reach_the_end int 1 run scoreboard players get #party dw.o_reach_the_end
execute store result storage gallery:note o_board_the_ferry int 1 run scoreboard players get #party dw.o_board_the_ferry
execute store result storage gallery:note o_cross_the_strait int 1 run scoreboard players get #party dw.o_cross_the_strait
execute store result storage gallery:note o_climb_onto_the_cabin int 1 run scoreboard players get #party dw.o_climb_onto_the_cabin
execute store result storage gallery:note o_walk_the_long_gallery int 1 run scoreboard players get #party dw.o_walk_the_long_gallery
execute store result storage gallery:note o_back_in_the_hall int 1 run scoreboard players get #party dw.o_back_in_the_hall
execute store result storage gallery:note o_hear_the_hall_fall_quiet int 1 run scoreboard players get #party dw.o_hear_the_hall_fall_quiet
execute store result storage gallery:note o_look_in_the_east_bay int 1 run scoreboard players get #party dw.o_look_in_the_east_bay
execute store result storage gallery:note o_look_in_the_west_bay int 1 run scoreboard players get #party dw.o_look_in_the_west_bay
execute store result storage gallery:note o_look_into_the_well int 1 run scoreboard players get #party dw.o_look_into_the_well
execute store result storage gallery:note o_open_the_bay_door int 1 run scoreboard players get #party dw.o_open_the_bay_door
execute store result storage gallery:note o_stand_at_the_arrival int 1 run scoreboard players get #party dw.o_stand_at_the_arrival
execute store result storage gallery:note o_stand_at_the_vantage int 1 run scoreboard players get #party dw.o_stand_at_the_vantage
execute store result storage gallery:note o_lift_the_lid int 1 run scoreboard players get #party dw.o_lift_the_lid
execute store result storage gallery:note o_scoop_the_axolotl int 1 run scoreboard players get #party dw.o_scoop_the_axolotl
execute store result storage gallery:note o_arrive_at_the_porch int 1 run scoreboard players get #party dw.o_arrive_at_the_porch
execute store result storage gallery:note o_reach_the_hall_end int 1 run scoreboard players get #party dw.o_reach_the_hall_end
execute store result storage gallery:note o_catch_the_hen int 1 run scoreboard players get #party dw.o_catch_the_hen
execute store result storage gallery:note o_ride_clover int 1 run scoreboard players get #party dw.o_ride_clover
execute store result storage gallery:note o_fish_off_the_slip int 1 run scoreboard players get #party dw.o_fish_off_the_slip
execute store result storage gallery:note o_lay_the_toll int 1 run scoreboard players get #party dw.o_lay_the_toll
execute store result storage gallery:note o_row_the_basin int 1 run scoreboard players get #party dw.o_row_the_basin
execute store result storage gallery:note o_open_the_crate int 1 run scoreboard players get #party dw.o_open_the_crate
execute store result storage gallery:note o_ask_the_groom int 1 run scoreboard players get #party dw.o_ask_the_groom
execute store result storage gallery:note o_ride_the_line int 1 run scoreboard players get #party dw.o_ride_the_line
execute store result storage gallery:note o_land_the_spark int 1 run scoreboard players get #party dw.o_land_the_spark
execute store result storage gallery:note o_enter_the_works int 1 run scoreboard players get #party dw.o_enter_the_works
execute store result storage gallery:note o_hit_the_target int 1 run scoreboard players get #party dw.o_hit_the_target
execute store result storage gallery:note o_stand_on_the_plate int 1 run scoreboard players get #party dw.o_stand_on_the_plate
execute store result storage gallery:note o_throw_the_levers int 1 run scoreboard players get #party dw.o_throw_the_levers
execute store result storage gallery:note o_enter_the_vault int 1 run scoreboard players get #party dw.o_enter_the_vault
execute store result storage gallery:note o_enter_the_cistern int 1 run scoreboard players get #party dw.o_enter_the_cistern
execute store result storage gallery:note o_climb_to_the_ledge int 1 run scoreboard players get #party dw.o_climb_to_the_ledge
execute store result storage gallery:note o_walk_the_culvert int 1 run scoreboard players get #party dw.o_walk_the_culvert
function gallery:creator/emit with storage gallery:note
