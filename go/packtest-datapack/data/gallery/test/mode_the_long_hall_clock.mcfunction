#> The Gallery: under mode `mode/the-long-hall` the clock of held `obj/climb-the-loft` stands still, and goes on from the second it showed when the mode is left (spec-0140)
# @environment gallery:solo/mode_the_long_hall_clock
# @dummy
# @timeout 1530

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
scoreboard players set #party dw.campaign 0
scoreboard players set #party dw.mode 0
scoreboard players set #party dw.f_boarded 0
scoreboard players set #party dw.f_count_reached 0
scoreboard players set #party dw.f_flight_relaid 0
scoreboard players set #party dw.f_gate_jammed 0
scoreboard players set #party dw.f_hall_open 0
scoreboard players set #party dw.f_hall_sealed 0
scoreboard players set #party dw.f_lid_fell 0
scoreboard players set #party dw.f_loft_went_dark 0
scoreboard players set #party dw.f_mark_struck 0
scoreboard players set #party dw.f_muster_cleared 0
scoreboard players set #party dw.f_plate_disarmed 0
scoreboard players set #party dw.f_read_the_label 0
scoreboard players set #party dw.f_saw_the_reliquary 0
scoreboard players set #party dw.f_sentinel_sunk 0
scoreboard players set #party dw.f_skipped_the_label 0
scoreboard players set #party dw.f_treads_held 0
scoreboard players set #party dw.f_valves_turned 0
scoreboard players set #party dw.c_muster_mustered 0
scoreboard players set #party dw.c_aboard_the_gull 0
scoreboard players set #party dw.c_hall_unsealed 0
scoreboard players set #party dw.c_labels_unread 0
scoreboard players set #party dw.c_lid_fell 0
scoreboard players set #party dw.c_hall_opened 0
scoreboard players set #party dw.c_muster_cleared 0
scoreboard players set #party dw.c_count_kept 0
scoreboard players set #party dw.c_spark_landed 0
scoreboard players set #party dw.c_works_plate_pressed 0
scoreboard players set #party dw.c_works_levers 0
scoreboard players set #party dw.c_works_target_hit 0
scoreboard players set #party dw.q_near_hall 0
scoreboard players set #party dw.qa_near_hall 0
scoreboard players set #party dw.o_hear_the_curator 0
scoreboard players set #party dw.o_press_the_case 0
scoreboard players set #party dw.o_take_the_emeralds 0
scoreboard players set #party dw.o_reach_the_counter 0
scoreboard players set #party dw.o_lay_an_emerald 0
scoreboard players set #party dw.o_take_the_seal 0
scoreboard players set #party dw.o_take_the_second_seal 0
scoreboard players set #party dw.o_raise_the_seal 0
scoreboard players set #party dw.q_far_hall 0
scoreboard players set #party dw.qa_far_hall 0
scoreboard players set #party dw.o_answer_the_marshal 0
scoreboard players set #party dw.o_clear_the_muster 0
scoreboard players set #party dw.o_take_the_bone 0
scoreboard players set #party dw.o_climb_the_loft 0
scoreboard players set #party dw.x_climb_the_loft 0
scoreboard players set #party dw.os_climb_the_loft 0
scoreboard players set #party dw.of_climb_the_loft 0
scoreboard players set #party dw.o_reach_the_end 0
scoreboard players set #party dw.o_board_the_ferry 0
scoreboard players set #party dw.o_cross_the_strait 0
scoreboard players set #party dw.o_climb_onto_the_cabin 0
scoreboard players set #party dw.o_walk_the_long_gallery 0
scoreboard players set #party dw.o_back_in_the_hall 0
scoreboard players set #party dw.o_hear_the_hall_fall_quiet 0
scoreboard players set #party dw.q_the_reliquary 0
scoreboard players set #party dw.qa_the_reliquary 0
scoreboard players set #party dw.o_look_in_the_east_bay 0
scoreboard players set #party dw.o_look_in_the_west_bay 0
scoreboard players set #party dw.o_look_into_the_well 0
scoreboard players set #party dw.o_open_the_bay_door 0
scoreboard players set #party dw.o_stand_at_the_arrival 0
scoreboard players set #party dw.os_stand_at_the_arrival 0
scoreboard players set #party dw.o_stand_at_the_vantage 0
scoreboard players set #party dw.os_stand_at_the_vantage 0
scoreboard players set #party dw.o_lift_the_lid 0
scoreboard players set #party dw.o_scoop_the_axolotl 0
scoreboard players set #party dw.q_long_hall 0
scoreboard players set #party dw.qa_long_hall 0
scoreboard players set #party dw.o_arrive_at_the_porch 0
scoreboard players set #party dw.o_reach_the_hall_end 0
scoreboard players set #party dw.o_catch_the_hen 0
scoreboard players set #party dw.o_ride_clover 0
scoreboard players set #party dw.o_fish_off_the_slip 0
scoreboard players set #party dw.o_lay_the_toll 0
scoreboard players set #party dw.o_row_the_basin 0
scoreboard players set #party dw.o_open_the_crate 0
scoreboard players set #party dw.o_ask_the_groom 0
scoreboard players set #party dw.o_ride_the_line 0
scoreboard players set #party dw.o_land_the_spark 0
scoreboard players set #party dw.o_enter_the_works 0
scoreboard players set #party dw.o_hit_the_target 0
scoreboard players set #party dw.o_stand_on_the_plate 0
scoreboard players set #party dw.o_throw_the_levers 0
scoreboard players set #party dw.o_enter_the_vault 0
scoreboard players set #party dw.o_enter_the_cistern 0
scoreboard players set #party dw.o_climb_to_the_ledge 0
scoreboard players set #party dw.o_walk_the_culvert 0
scoreboard players set #party dw.qa_near_hall 1
scoreboard players set #party dw.s_labels_read 0
scoreboard players set #party dw.s_bounty 0
scoreboard players set #party dw.s_sentinel_hits 0
scoreboard players set #party dw.s_gallery_crossings 0
scoreboard players set #party dw.s_long_hall_crossings 0
scoreboard players set #party dw.s_valve_round 0
scoreboard players set #party dw.s_hearth_struck 0
scoreboard players set #party dw.s_bay_knocks 0
scoreboard players set #party dw.s_muster_mustered 0
scoreboard players set #party dw.s_usher_at_the_door 0
scoreboard players set #party dw.s_copyist_at_the_desk 0
scoreboard players set #party dw.s_villagers_about 0
scoreboard players set #party dw.s_aboard_the_gull 0
scoreboard players set #party dw.o_climb_the_loft 0
scoreboard players set #party dw.x_climb_the_loft 0
scoreboard players set #party dw.os_climb_the_loft 0
scoreboard players set #party dw.q_far_hall 0
scoreboard players set #act_climb_the_loft dw.sys 0
scoreboard players set #lx_climb_the_loft dw.sys 0
scoreboard players set #party dw.of_climb_the_loft 0
scoreboard players set #party dw.o_answer_the_marshal 1
scoreboard players set #party dw.o_clear_the_muster 1
scoreboard players set #party dw.o_take_the_bone 1
scoreboard players set #party dw.o_walk_the_long_gallery 1
scoreboard players set #party dw.o_back_in_the_hall 1
scoreboard players set #party dw.f_muster_cleared 1
scoreboard players set #party dw.f_treads_held 1
scoreboard players set #party dw.f_hall_sealed 0
scoreboard players set #party dw.qa_far_hall 1
scoreboard players set #party dw.qa_near_hall 0
scoreboard players set #party dw.qa_the_reliquary 0
scoreboard players set #party dw.qa_long_hall 0
scoreboard players set #party dw.mode 0
scoreboard players operation #pt_md_a0 dw.sys = #party dw.qa_long_hall
scoreboard players operation #pt_md_d0 dw.sys = #party dw.q_long_hall
scoreboard players set #party dw.qa_long_hall 1
scoreboard players set #party dw.q_long_hall 0
scoreboard players set #party dw.mode 0
function gallery:activate_o_climb_the_loft
assert score #lt_climb_the_loft dw.sys matches 35
function gallery:mode_the_long_hall_enter
assert score #party dw.mode matches 1
assert score #mh_climb_the_loft dw.sys matches 1..
await delay 725t
assert score #party dw.mode matches 1
assert score #lt_climb_the_loft dw.sys matches 35
execute store success score #pt_mc dw.sys if score #party dw.x_climb_the_loft matches 1
assert score #pt_mc dw.sys matches 0
assert score #lx_climb_the_loft dw.sys matches 0
execute if score #party dw.mode matches 1 run function gallery:mode_off
assert score #party dw.mode matches 0
assert score #mh_climb_the_loft dw.sys matches 0
await delay 25t
assert score #lt_climb_the_loft dw.sys matches 34
execute store success score #pt_mc dw.sys if score #party dw.x_climb_the_loft matches 1
assert score #pt_mc dw.sys matches 0
await delay 680t
assert score #party dw.x_climb_the_loft matches 1
scoreboard players set #party dw.qa_far_hall 0
scoreboard players set #party dw.o_climb_the_loft 0
scoreboard players set #party dw.x_climb_the_loft 0
scoreboard players set #party dw.os_climb_the_loft 0
scoreboard players set #party dw.q_far_hall 0
scoreboard players set #act_climb_the_loft dw.sys 0
scoreboard players set #lx_climb_the_loft dw.sys 0
scoreboard players set #party dw.of_climb_the_loft 0
scoreboard players set #party dw.o_answer_the_marshal 0
scoreboard players set #party dw.o_clear_the_muster 0
scoreboard players set #party dw.o_take_the_bone 0
scoreboard players set #party dw.o_walk_the_long_gallery 0
scoreboard players set #party dw.o_back_in_the_hall 0
scoreboard players set #party dw.f_muster_cleared 0
scoreboard players set #party dw.f_treads_held 0
scoreboard players operation #party dw.qa_long_hall = #pt_md_a0 dw.sys
scoreboard players operation #party dw.q_long_hall = #pt_md_d0 dw.sys
# The pressables this template's drive may have written, laid back.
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
setblock 7 67 9 minecraft:smooth_stone_slab[type=bottom]
setblock 14 67 27 minecraft:stone_button[face=floor,facing=north]
setblock 5 67 9 minecraft:campfire[facing=north,lit=true,signal_fire=false,waterlogged=false]
setblock 26 67 9 minecraft:oak_button[face=floor,facing=north]
setblock 13 67 27 minecraft:lever[face=floor,facing=north,powered=false]
setblock 12 67 27 minecraft:stone_button[face=floor,facing=north]
