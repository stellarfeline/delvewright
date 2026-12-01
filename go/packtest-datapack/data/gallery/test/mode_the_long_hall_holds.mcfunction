#> The Gallery: mode `mode/the-long-hall` holds every quest but the 1 it keeps — not told, not completable — gives them back when it is left, and is left when what it keeps is done (spec-0140)
# @environment gallery:solo/mode_the_long_hall_holds
# @dummy
# @timeout 100

scoreboard players reset @s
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
scoreboard players set #party dw.o_arrive_at_the_porch 0
scoreboard players set #party dw.qa_long_hall 1
scoreboard players set #party dw.o_hear_the_curator 0
scoreboard players set #party dw.qa_near_hall 1
scoreboard players set #party dw.mode 0
scoreboard players set #party dw.f_hall_sealed 0
scoreboard players set #party dw.f_hall_sealed 0
scoreboard players set #party dw.s_labels_read 9
scoreboard players operation #pt_md_a0 dw.sys = #party dw.qa_long_hall
scoreboard players operation #pt_md_d0 dw.sys = #party dw.q_long_hall
scoreboard players set #party dw.qa_long_hall 1
scoreboard players set #party dw.q_long_hall 0
scoreboard players set #party dw.mode 0
scoreboard players set #pt_md dw.sys 0
execute if score #party dw.qa_near_hall matches 1 unless score #party dw.mode matches 1 unless score #party dw.f_hall_sealed matches 1 if score #party dw.s_labels_read matches ..9 unless score #party dw.f_hall_sealed matches 1 unless score #party dw.o_hear_the_curator matches 1 run scoreboard players set #pt_md dw.sys 1
assert score #pt_md dw.sys matches 1
scoreboard players set #pt_md dw.sys 0
execute if score #party dw.qa_near_hall matches 1 unless score #party dw.mode matches 1 unless score #party dw.f_hall_sealed matches 1 if score #party dw.s_labels_read matches ..9 unless score #party dw.f_hall_sealed matches 1 unless score #party dw.o_hear_the_curator matches 1 run scoreboard players set #pt_md dw.sys 1
assert score #pt_md dw.sys matches 1
scoreboard players set #pt_md dw.sys 0
execute if score #party dw.qa_long_hall matches 1 unless score #party dw.o_arrive_at_the_porch matches 1 run scoreboard players set #pt_md dw.sys 1
assert score #pt_md dw.sys matches 1
function gallery:mode_the_long_hall_enter
assert score #party dw.mode matches 1
scoreboard players set #pt_md dw.sys 0
execute if score #party dw.qa_near_hall matches 1 unless score #party dw.mode matches 1 unless score #party dw.f_hall_sealed matches 1 if score #party dw.s_labels_read matches ..9 unless score #party dw.f_hall_sealed matches 1 unless score #party dw.o_hear_the_curator matches 1 run scoreboard players set #pt_md dw.sys 1
assert score #pt_md dw.sys matches 0
scoreboard players set #pt_md dw.sys 0
execute if score #party dw.qa_near_hall matches 1 unless score #party dw.mode matches 1 unless score #party dw.f_hall_sealed matches 1 if score #party dw.s_labels_read matches ..9 unless score #party dw.f_hall_sealed matches 1 unless score #party dw.o_hear_the_curator matches 1 run scoreboard players set #pt_md dw.sys 1
assert score #pt_md dw.sys matches 0
scoreboard players set #pt_md dw.sys 0
execute if score #party dw.qa_long_hall matches 1 unless score #party dw.o_arrive_at_the_porch matches 1 run scoreboard players set #pt_md dw.sys 1
assert score #pt_md dw.sys matches 1
execute if score #party dw.mode matches 1 run function gallery:mode_off
assert score #party dw.mode matches 0
scoreboard players set #pt_md dw.sys 0
execute if score #party dw.qa_near_hall matches 1 unless score #party dw.mode matches 1 unless score #party dw.f_hall_sealed matches 1 if score #party dw.s_labels_read matches ..9 unless score #party dw.f_hall_sealed matches 1 unless score #party dw.o_hear_the_curator matches 1 run scoreboard players set #pt_md dw.sys 1
assert score #pt_md dw.sys matches 1
scoreboard players set #pt_md dw.sys 0
execute if score #party dw.qa_near_hall matches 1 unless score #party dw.mode matches 1 unless score #party dw.f_hall_sealed matches 1 if score #party dw.s_labels_read matches ..9 unless score #party dw.f_hall_sealed matches 1 unless score #party dw.o_hear_the_curator matches 1 run scoreboard players set #pt_md dw.sys 1
assert score #pt_md dw.sys matches 1
scoreboard players set #pt_md dw.sys 0
execute if score #party dw.qa_long_hall matches 1 unless score #party dw.o_arrive_at_the_porch matches 1 run scoreboard players set #pt_md dw.sys 1
assert score #pt_md dw.sys matches 1
function gallery:mode_the_long_hall_enter
assert score #party dw.mode matches 1
scoreboard players set #party dw.q_long_hall 1
function gallery:mode_the_long_hall_settle
assert score #party dw.mode matches 0
function gallery:mode_the_long_hall_enter
assert score #party dw.mode matches 0
scoreboard players operation #party dw.qa_long_hall = #pt_md_a0 dw.sys
scoreboard players operation #party dw.q_long_hall = #pt_md_d0 dw.sys
