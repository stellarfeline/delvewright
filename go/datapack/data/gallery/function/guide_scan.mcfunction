execute store success score #gs_hear_the_curator dw.guide if score #party dw.qa_near_hall matches 1 unless score #party dw.mode matches 1 unless score #party dw.f_hall_sealed matches 1 if score #party dw.s_labels_read matches ..9 unless score #party dw.f_hall_sealed matches 1 unless score #party dw.o_hear_the_curator matches 1
execute if score #party dw.o_hear_the_curator matches 1 run scoreboard players set #gs_hear_the_curator dw.guide 2
execute unless score #gs_hear_the_curator dw.guide = #gsl_hear_the_curator dw.guide run scoreboard players add #epoch dw.guide 1
scoreboard players operation #gsl_hear_the_curator dw.guide = #gs_hear_the_curator dw.guide
execute store success score #gs_press_the_case dw.guide if score #party dw.qa_near_hall matches 1 unless score #party dw.mode matches 1 if score #party dw.o_hear_the_curator matches 1 unless score #party dw.f_hall_sealed matches 1 if score #party dw.s_labels_read matches ..9 unless score #party dw.f_hall_sealed matches 1 unless score #party dw.o_press_the_case matches 1
execute if score #party dw.o_press_the_case matches 1 run scoreboard players set #gs_press_the_case dw.guide 2
execute unless score #gs_press_the_case dw.guide = #gsl_press_the_case dw.guide run scoreboard players add #epoch dw.guide 1
scoreboard players operation #gsl_press_the_case dw.guide = #gs_press_the_case dw.guide
execute store success score #gs_take_the_emeralds dw.guide if score #party dw.qa_near_hall matches 1 unless score #party dw.mode matches 1 if score #party dw.o_press_the_case matches 1 unless score #party dw.f_hall_sealed matches 1 if score #party dw.s_labels_read matches ..9 unless score #party dw.f_hall_sealed matches 1 unless score #party dw.o_take_the_emeralds matches 1
execute if score #party dw.o_take_the_emeralds matches 1 run scoreboard players set #gs_take_the_emeralds dw.guide 2
execute unless score #gs_take_the_emeralds dw.guide = #gsl_take_the_emeralds dw.guide run scoreboard players add #epoch dw.guide 1
scoreboard players operation #gsl_take_the_emeralds dw.guide = #gs_take_the_emeralds dw.guide
execute store success score #gs_reach_the_counter dw.guide if score #party dw.qa_near_hall matches 1 unless score #party dw.mode matches 1 if score #party dw.o_take_the_emeralds matches 1 if score #party dw.f_sentinel_sunk matches 1 if score #party dw.f_valves_turned matches 1 unless score #party dw.f_hall_sealed matches 1 if score #party dw.s_labels_read matches ..9 unless score #party dw.f_hall_sealed matches 1 unless score #party dw.o_reach_the_counter matches 1
execute if score #party dw.o_reach_the_counter matches 1 run scoreboard players set #gs_reach_the_counter dw.guide 2
execute unless score #gs_reach_the_counter dw.guide = #gsl_reach_the_counter dw.guide run scoreboard players add #epoch dw.guide 1
scoreboard players operation #gsl_reach_the_counter dw.guide = #gs_reach_the_counter dw.guide
execute store success score #gs_lay_an_emerald dw.guide if score #party dw.qa_near_hall matches 1 unless score #party dw.mode matches 1 if score #party dw.o_reach_the_counter matches 1 unless score #party dw.f_hall_sealed matches 1 if score #party dw.s_labels_read matches ..9 unless score #party dw.o_lay_an_emerald matches 1
execute if score #party dw.o_lay_an_emerald matches 1 run scoreboard players set #gs_lay_an_emerald dw.guide 2
execute unless score #gs_lay_an_emerald dw.guide = #gsl_lay_an_emerald dw.guide run scoreboard players add #epoch dw.guide 1
scoreboard players operation #gsl_lay_an_emerald dw.guide = #gs_lay_an_emerald dw.guide
execute store success score #gs_take_the_seal dw.guide if score #party dw.qa_near_hall matches 1 unless score #party dw.mode matches 1 if score #party dw.o_take_the_emeralds matches 1 if score #party dw.f_mark_struck matches 1 unless score #party dw.f_hall_sealed matches 1 unless score #party dw.o_take_the_seal matches 1
execute if score #party dw.o_take_the_seal matches 1 run scoreboard players set #gs_take_the_seal dw.guide 2
execute unless score #gs_take_the_seal dw.guide = #gsl_take_the_seal dw.guide run scoreboard players add #epoch dw.guide 1
scoreboard players operation #gsl_take_the_seal dw.guide = #gs_take_the_seal dw.guide
execute store success score #gs_take_the_second_seal dw.guide if score #party dw.qa_near_hall matches 1 unless score #party dw.mode matches 1 if score #party dw.o_take_the_emeralds matches 1 if score #party dw.f_mark_struck matches 1 unless score #party dw.f_hall_sealed matches 1 unless score #party dw.o_take_the_second_seal matches 1
execute if score #party dw.o_take_the_second_seal matches 1 run scoreboard players set #gs_take_the_second_seal dw.guide 2
execute unless score #gs_take_the_second_seal dw.guide = #gsl_take_the_second_seal dw.guide run scoreboard players add #epoch dw.guide 1
scoreboard players operation #gsl_take_the_second_seal dw.guide = #gs_take_the_second_seal dw.guide
execute store success score #gs_raise_the_seal dw.guide if score #party dw.qa_near_hall matches 1 unless score #party dw.mode matches 1 if score #party dw.o_take_the_seal matches 1 unless score #party dw.f_hall_sealed matches 1 if score #party dw.s_labels_read matches ..9 unless score #party dw.f_hall_sealed matches 1 unless score #party dw.o_raise_the_seal matches 1
execute if score #party dw.o_raise_the_seal matches 1 run scoreboard players set #gs_raise_the_seal dw.guide 2
execute unless score #gs_raise_the_seal dw.guide = #gsl_raise_the_seal dw.guide run scoreboard players add #epoch dw.guide 1
scoreboard players operation #gsl_raise_the_seal dw.guide = #gs_raise_the_seal dw.guide
execute store success score #gs_answer_the_marshal dw.guide if score #party dw.qa_far_hall matches 1 unless score #party dw.mode matches 1 if score #party dw.o_back_in_the_hall matches 1 unless score #party dw.f_hall_sealed matches 1 unless score #party dw.o_answer_the_marshal matches 1
execute if score #party dw.o_answer_the_marshal matches 1 run scoreboard players set #gs_answer_the_marshal dw.guide 2
execute unless score #gs_answer_the_marshal dw.guide = #gsl_answer_the_marshal dw.guide run scoreboard players add #epoch dw.guide 1
scoreboard players operation #gsl_answer_the_marshal dw.guide = #gs_answer_the_marshal dw.guide
execute store success score #gs_clear_the_muster dw.guide if score #party dw.qa_far_hall matches 1 unless score #party dw.mode matches 1 if score #party dw.o_answer_the_marshal matches 1 unless score #party dw.f_hall_sealed matches 1 if score #party dw.s_labels_read matches ..9 if score #party dw.s_labels_read matches ..9 unless score #party dw.o_clear_the_muster matches 1
execute if score #party dw.o_clear_the_muster matches 1 run scoreboard players set #gs_clear_the_muster dw.guide 2
execute unless score #gs_clear_the_muster dw.guide = #gsl_clear_the_muster dw.guide run scoreboard players add #epoch dw.guide 1
scoreboard players operation #gsl_clear_the_muster dw.guide = #gs_clear_the_muster dw.guide
execute store success score #gs_take_the_bone dw.guide if score #party dw.qa_far_hall matches 1 unless score #party dw.mode matches 1 if score #party dw.o_clear_the_muster matches 1 if score #party dw.f_muster_cleared matches 1 unless score #party dw.f_hall_sealed matches 1 if score #party dw.s_labels_read matches ..9 unless score #party dw.o_take_the_bone matches 1
execute if score #party dw.o_take_the_bone matches 1 run scoreboard players set #gs_take_the_bone dw.guide 2
execute unless score #gs_take_the_bone dw.guide = #gsl_take_the_bone dw.guide run scoreboard players add #epoch dw.guide 1
scoreboard players operation #gsl_take_the_bone dw.guide = #gs_take_the_bone dw.guide
execute store success score #gs_climb_the_loft dw.guide if score #party dw.qa_far_hall matches 1 unless score #party dw.mode matches 1 if score #party dw.o_walk_the_long_gallery matches 1 if score #party dw.f_muster_cleared matches 1 if score #party dw.f_treads_held matches 1 unless score #party dw.f_hall_sealed matches 1 unless score #party dw.o_climb_the_loft matches 1 unless score #party dw.x_climb_the_loft matches 1 unless score #party dw.of_climb_the_loft matches 1
execute if score #party dw.o_climb_the_loft matches 1 run scoreboard players set #gs_climb_the_loft dw.guide 2
execute unless score #gs_climb_the_loft dw.guide = #gsl_climb_the_loft dw.guide run scoreboard players add #epoch dw.guide 1
scoreboard players operation #gsl_climb_the_loft dw.guide = #gs_climb_the_loft dw.guide
execute store success score #gs_reach_the_end dw.guide if score #party dw.qa_far_hall matches 1 unless score #party dw.mode matches 1 if score #party dw.o_climb_onto_the_cabin matches 1 if score #party dw.f_muster_cleared matches 1 if score #party dw.s_labels_read matches 1.. unless score #party dw.o_reach_the_end matches 1
execute if score #party dw.o_reach_the_end matches 1 run scoreboard players set #gs_reach_the_end dw.guide 2
execute unless score #gs_reach_the_end dw.guide = #gsl_reach_the_end dw.guide run scoreboard players add #epoch dw.guide 1
scoreboard players operation #gsl_reach_the_end dw.guide = #gs_reach_the_end dw.guide
execute store success score #gs_board_the_ferry dw.guide if score #party dw.qa_far_hall matches 1 unless score #party dw.mode matches 1 if score #party dw.os_climb_the_loft matches 1 if score #party dw.f_muster_cleared matches 1 unless score #party dw.o_board_the_ferry matches 1
execute if score #party dw.o_board_the_ferry matches 1 run scoreboard players set #gs_board_the_ferry dw.guide 2
execute unless score #gs_board_the_ferry dw.guide = #gsl_board_the_ferry dw.guide run scoreboard players add #epoch dw.guide 1
scoreboard players operation #gsl_board_the_ferry dw.guide = #gs_board_the_ferry dw.guide
execute store success score #gs_cross_the_strait dw.guide if score #party dw.qa_far_hall matches 1 unless score #party dw.mode matches 1 if score #party dw.o_board_the_ferry matches 1 if score #party dw.f_muster_cleared matches 1 unless score #party dw.o_cross_the_strait matches 1
execute if score #party dw.o_cross_the_strait matches 1 run scoreboard players set #gs_cross_the_strait dw.guide 2
execute unless score #gs_cross_the_strait dw.guide = #gsl_cross_the_strait dw.guide run scoreboard players add #epoch dw.guide 1
scoreboard players operation #gsl_cross_the_strait dw.guide = #gs_cross_the_strait dw.guide
execute store success score #gs_climb_onto_the_cabin dw.guide if score #party dw.qa_far_hall matches 1 unless score #party dw.mode matches 1 if score #party dw.o_cross_the_strait matches 1 if score #party dw.f_muster_cleared matches 1 unless score #party dw.o_climb_onto_the_cabin matches 1
execute if score #party dw.o_climb_onto_the_cabin matches 1 run scoreboard players set #gs_climb_onto_the_cabin dw.guide 2
execute unless score #gs_climb_onto_the_cabin dw.guide = #gsl_climb_onto_the_cabin dw.guide run scoreboard players add #epoch dw.guide 1
scoreboard players operation #gsl_climb_onto_the_cabin dw.guide = #gs_climb_onto_the_cabin dw.guide
execute store success score #gs_walk_the_long_gallery dw.guide if score #party dw.qa_far_hall matches 1 unless score #party dw.mode matches 1 if score #party dw.o_take_the_bone matches 1 if score #party dw.f_muster_cleared matches 1 unless score #party dw.f_hall_sealed matches 1 unless score #party dw.o_walk_the_long_gallery matches 1
execute if score #party dw.o_walk_the_long_gallery matches 1 run scoreboard players set #gs_walk_the_long_gallery dw.guide 2
execute unless score #gs_walk_the_long_gallery dw.guide = #gsl_walk_the_long_gallery dw.guide run scoreboard players add #epoch dw.guide 1
scoreboard players operation #gsl_walk_the_long_gallery dw.guide = #gs_walk_the_long_gallery dw.guide
execute store success score #gs_back_in_the_hall dw.guide if score #party dw.qa_far_hall matches 1 unless score #party dw.mode matches 1 unless score #party dw.o_back_in_the_hall matches 1
execute if score #party dw.o_back_in_the_hall matches 1 run scoreboard players set #gs_back_in_the_hall dw.guide 2
execute unless score #gs_back_in_the_hall dw.guide = #gsl_back_in_the_hall dw.guide run scoreboard players add #epoch dw.guide 1
scoreboard players operation #gsl_back_in_the_hall dw.guide = #gs_back_in_the_hall dw.guide
execute store success score #gs_hear_the_hall_fall_quiet dw.guide if score #party dw.qa_far_hall matches 1 unless score #party dw.mode matches 1 if score #party dw.o_clear_the_muster matches 1 if score #party dw.f_hall_open matches 1 unless score #party dw.f_hall_sealed matches 1 if score #party dw.s_labels_read matches ..9 if score #party dw.s_labels_read matches ..9 unless score #party dw.o_hear_the_hall_fall_quiet matches 1
execute if score #party dw.o_hear_the_hall_fall_quiet matches 1 run scoreboard players set #gs_hear_the_hall_fall_quiet dw.guide 2
execute unless score #gs_hear_the_hall_fall_quiet dw.guide = #gsl_hear_the_hall_fall_quiet dw.guide run scoreboard players add #epoch dw.guide 1
scoreboard players operation #gsl_hear_the_hall_fall_quiet dw.guide = #gs_hear_the_hall_fall_quiet dw.guide
execute store success score #gs_look_in_the_east_bay dw.guide if score #party dw.qa_the_reliquary matches 1 unless score #party dw.mode matches 1 unless score #party dw.o_look_in_the_east_bay matches 1
execute if score #party dw.o_look_in_the_east_bay matches 1 run scoreboard players set #gs_look_in_the_east_bay dw.guide 2
execute unless score #gs_look_in_the_east_bay dw.guide = #gsl_look_in_the_east_bay dw.guide run scoreboard players add #epoch dw.guide 1
scoreboard players operation #gsl_look_in_the_east_bay dw.guide = #gs_look_in_the_east_bay dw.guide
execute store success score #gs_look_in_the_west_bay dw.guide if score #party dw.qa_the_reliquary matches 1 unless score #party dw.mode matches 1 if score #party dw.f_count_reached matches 1 unless score #party dw.o_look_in_the_west_bay matches 1
execute if score #party dw.o_look_in_the_west_bay matches 1 run scoreboard players set #gs_look_in_the_west_bay dw.guide 2
execute unless score #gs_look_in_the_west_bay dw.guide = #gsl_look_in_the_west_bay dw.guide run scoreboard players add #epoch dw.guide 1
scoreboard players operation #gsl_look_in_the_west_bay dw.guide = #gs_look_in_the_west_bay dw.guide
execute store success score #gs_look_into_the_well dw.guide if score #party dw.qa_the_reliquary matches 1 unless score #party dw.mode matches 1 if score #party dw.o_look_in_the_east_bay matches 1 if score #party dw.o_look_in_the_west_bay matches 1 unless score #party dw.o_look_into_the_well matches 1
execute if score #party dw.o_look_into_the_well matches 1 run scoreboard players set #gs_look_into_the_well dw.guide 2
execute unless score #gs_look_into_the_well dw.guide = #gsl_look_into_the_well dw.guide run scoreboard players add #epoch dw.guide 1
scoreboard players operation #gsl_look_into_the_well dw.guide = #gs_look_into_the_well dw.guide
execute store success score #gs_open_the_bay_door dw.guide if score #party dw.qa_the_reliquary matches 1 unless score #party dw.mode matches 1 if score #party dw.o_look_in_the_east_bay matches 1 unless score #party dw.o_open_the_bay_door matches 1
execute if score #party dw.o_open_the_bay_door matches 1 run scoreboard players set #gs_open_the_bay_door dw.guide 2
execute unless score #gs_open_the_bay_door dw.guide = #gsl_open_the_bay_door dw.guide run scoreboard players add #epoch dw.guide 1
scoreboard players operation #gsl_open_the_bay_door dw.guide = #gs_open_the_bay_door dw.guide
execute store success score #gs_stand_at_the_arrival dw.guide if score #party dw.qa_the_reliquary matches 1 unless score #party dw.mode matches 1 if score #party dw.o_open_the_bay_door matches 1 unless score #party dw.o_stand_at_the_arrival matches 1 unless score #party dw.os_stand_at_the_arrival matches 1
execute if score #party dw.o_stand_at_the_arrival matches 1 run scoreboard players set #gs_stand_at_the_arrival dw.guide 2
execute unless score #gs_stand_at_the_arrival dw.guide = #gsl_stand_at_the_arrival dw.guide run scoreboard players add #epoch dw.guide 1
scoreboard players operation #gsl_stand_at_the_arrival dw.guide = #gs_stand_at_the_arrival dw.guide
execute store success score #gs_stand_at_the_vantage dw.guide if score #party dw.qa_the_reliquary matches 1 unless score #party dw.mode matches 1 if score #party dw.o_open_the_bay_door matches 1 unless score #party dw.o_stand_at_the_vantage matches 1 unless score #party dw.os_stand_at_the_vantage matches 1
execute if score #party dw.o_stand_at_the_vantage matches 1 run scoreboard players set #gs_stand_at_the_vantage dw.guide 2
execute unless score #gs_stand_at_the_vantage dw.guide = #gsl_stand_at_the_vantage dw.guide run scoreboard players add #epoch dw.guide 1
scoreboard players operation #gsl_stand_at_the_vantage dw.guide = #gs_stand_at_the_vantage dw.guide
execute store success score #gs_lift_the_lid dw.guide if score #party dw.qa_the_reliquary matches 1 unless score #party dw.mode matches 1 if score #party dw.o_open_the_bay_door matches 1 if score #q_lift_the_lid_0 dw.sys matches 1.. unless score #party dw.o_lift_the_lid matches 1
execute if score #party dw.o_lift_the_lid matches 1 run scoreboard players set #gs_lift_the_lid dw.guide 2
execute unless score #gs_lift_the_lid dw.guide = #gsl_lift_the_lid dw.guide run scoreboard players add #epoch dw.guide 1
scoreboard players operation #gsl_lift_the_lid dw.guide = #gs_lift_the_lid dw.guide
execute store success score #gs_scoop_the_axolotl dw.guide if score #party dw.qa_the_reliquary matches 1 unless score #party dw.mode matches 1 if score #party dw.o_look_in_the_east_bay matches 1 unless score #party dw.o_scoop_the_axolotl matches 1
execute if score #party dw.o_scoop_the_axolotl matches 1 run scoreboard players set #gs_scoop_the_axolotl dw.guide 2
execute unless score #gs_scoop_the_axolotl dw.guide = #gsl_scoop_the_axolotl dw.guide run scoreboard players add #epoch dw.guide 1
scoreboard players operation #gsl_scoop_the_axolotl dw.guide = #gs_scoop_the_axolotl dw.guide
execute store success score #gs_reach_the_hall_end dw.guide if score #party dw.qa_long_hall matches 1 if score #party dw.o_arrive_at_the_porch matches 1 unless score #party dw.o_reach_the_hall_end matches 1
execute if score #party dw.o_reach_the_hall_end matches 1 run scoreboard players set #gs_reach_the_hall_end dw.guide 2
execute unless score #gs_reach_the_hall_end dw.guide = #gsl_reach_the_hall_end dw.guide run scoreboard players add #epoch dw.guide 1
scoreboard players operation #gsl_reach_the_hall_end dw.guide = #gs_reach_the_hall_end dw.guide
execute store success score #gs_catch_the_hen dw.guide if score #party dw.qa_long_hall matches 1 if score #party dw.o_reach_the_hall_end matches 1 unless score #party dw.o_catch_the_hen matches 1
execute if score #party dw.o_catch_the_hen matches 1 run scoreboard players set #gs_catch_the_hen dw.guide 2
execute unless score #gs_catch_the_hen dw.guide = #gsl_catch_the_hen dw.guide run scoreboard players add #epoch dw.guide 1
scoreboard players operation #gsl_catch_the_hen dw.guide = #gs_catch_the_hen dw.guide
execute store success score #gs_ride_clover dw.guide if score #party dw.qa_long_hall matches 1 if score #party dw.o_catch_the_hen matches 1 unless score #party dw.o_ride_clover matches 1
execute if score #party dw.o_ride_clover matches 1 run scoreboard players set #gs_ride_clover dw.guide 2
execute unless score #gs_ride_clover dw.guide = #gsl_ride_clover dw.guide run scoreboard players add #epoch dw.guide 1
scoreboard players operation #gsl_ride_clover dw.guide = #gs_ride_clover dw.guide
execute store success score #gs_fish_off_the_slip dw.guide if score #party dw.qa_long_hall matches 1 if score #party dw.o_ride_clover matches 1 unless score #party dw.o_fish_off_the_slip matches 1
execute if score #party dw.o_fish_off_the_slip matches 1 run scoreboard players set #gs_fish_off_the_slip dw.guide 2
execute unless score #gs_fish_off_the_slip dw.guide = #gsl_fish_off_the_slip dw.guide run scoreboard players add #epoch dw.guide 1
scoreboard players operation #gsl_fish_off_the_slip dw.guide = #gs_fish_off_the_slip dw.guide
execute store success score #gs_lay_the_toll dw.guide if score #party dw.qa_long_hall matches 1 if score #party dw.o_fish_off_the_slip matches 1 unless score #party dw.o_lay_the_toll matches 1
execute if score #party dw.o_lay_the_toll matches 1 run scoreboard players set #gs_lay_the_toll dw.guide 2
execute unless score #gs_lay_the_toll dw.guide = #gsl_lay_the_toll dw.guide run scoreboard players add #epoch dw.guide 1
scoreboard players operation #gsl_lay_the_toll dw.guide = #gs_lay_the_toll dw.guide
execute store success score #gs_row_the_basin dw.guide if score #party dw.qa_long_hall matches 1 if score #party dw.o_lay_the_toll matches 1 unless score #party dw.o_row_the_basin matches 1
execute if score #party dw.o_row_the_basin matches 1 run scoreboard players set #gs_row_the_basin dw.guide 2
execute unless score #gs_row_the_basin dw.guide = #gsl_row_the_basin dw.guide run scoreboard players add #epoch dw.guide 1
scoreboard players operation #gsl_row_the_basin dw.guide = #gs_row_the_basin dw.guide
execute store success score #gs_open_the_crate dw.guide if score #party dw.qa_long_hall matches 1 if score #party dw.o_row_the_basin matches 1 unless score #party dw.o_open_the_crate matches 1
execute if score #party dw.o_open_the_crate matches 1 run scoreboard players set #gs_open_the_crate dw.guide 2
execute unless score #gs_open_the_crate dw.guide = #gsl_open_the_crate dw.guide run scoreboard players add #epoch dw.guide 1
scoreboard players operation #gsl_open_the_crate dw.guide = #gs_open_the_crate dw.guide
execute store success score #gs_ask_the_groom dw.guide if score #party dw.qa_long_hall matches 1 if score #party dw.o_open_the_crate matches 1 unless score #party dw.o_ask_the_groom matches 1
execute if score #party dw.o_ask_the_groom matches 1 run scoreboard players set #gs_ask_the_groom dw.guide 2
execute unless score #gs_ask_the_groom dw.guide = #gsl_ask_the_groom dw.guide run scoreboard players add #epoch dw.guide 1
scoreboard players operation #gsl_ask_the_groom dw.guide = #gs_ask_the_groom dw.guide
execute store success score #gs_land_the_spark dw.guide if score #party dw.qa_long_hall matches 1 if score #party dw.o_ride_the_line matches 1 unless score #party dw.o_land_the_spark matches 1
execute if score #party dw.o_land_the_spark matches 1 run scoreboard players set #gs_land_the_spark dw.guide 2
execute unless score #gs_land_the_spark dw.guide = #gsl_land_the_spark dw.guide run scoreboard players add #epoch dw.guide 1
scoreboard players operation #gsl_land_the_spark dw.guide = #gs_land_the_spark dw.guide
execute store success score #gs_enter_the_works dw.guide if score #party dw.qa_long_hall matches 1 if score #party dw.o_land_the_spark matches 1 unless score #party dw.o_enter_the_works matches 1
execute if score #party dw.o_enter_the_works matches 1 run scoreboard players set #gs_enter_the_works dw.guide 2
execute unless score #gs_enter_the_works dw.guide = #gsl_enter_the_works dw.guide run scoreboard players add #epoch dw.guide 1
scoreboard players operation #gsl_enter_the_works dw.guide = #gs_enter_the_works dw.guide
execute store success score #gs_hit_the_target dw.guide if score #party dw.qa_long_hall matches 1 if score #party dw.o_enter_the_works matches 1 unless score #party dw.o_hit_the_target matches 1
execute if score #party dw.o_hit_the_target matches 1 run scoreboard players set #gs_hit_the_target dw.guide 2
execute unless score #gs_hit_the_target dw.guide = #gsl_hit_the_target dw.guide run scoreboard players add #epoch dw.guide 1
scoreboard players operation #gsl_hit_the_target dw.guide = #gs_hit_the_target dw.guide
execute store success score #gs_stand_on_the_plate dw.guide if score #party dw.qa_long_hall matches 1 if score #party dw.o_hit_the_target matches 1 unless score #party dw.o_stand_on_the_plate matches 1
execute if score #party dw.o_stand_on_the_plate matches 1 run scoreboard players set #gs_stand_on_the_plate dw.guide 2
execute unless score #gs_stand_on_the_plate dw.guide = #gsl_stand_on_the_plate dw.guide run scoreboard players add #epoch dw.guide 1
scoreboard players operation #gsl_stand_on_the_plate dw.guide = #gs_stand_on_the_plate dw.guide
execute store success score #gs_throw_the_levers dw.guide if score #party dw.qa_long_hall matches 1 if score #party dw.o_stand_on_the_plate matches 1 unless score #party dw.o_throw_the_levers matches 1
execute if score #party dw.o_throw_the_levers matches 1 run scoreboard players set #gs_throw_the_levers dw.guide 2
execute unless score #gs_throw_the_levers dw.guide = #gsl_throw_the_levers dw.guide run scoreboard players add #epoch dw.guide 1
scoreboard players operation #gsl_throw_the_levers dw.guide = #gs_throw_the_levers dw.guide
execute store success score #gs_enter_the_vault dw.guide if score #party dw.qa_long_hall matches 1 if score #party dw.o_throw_the_levers matches 1 unless score #party dw.o_enter_the_vault matches 1
execute if score #party dw.o_enter_the_vault matches 1 run scoreboard players set #gs_enter_the_vault dw.guide 2
execute unless score #gs_enter_the_vault dw.guide = #gsl_enter_the_vault dw.guide run scoreboard players add #epoch dw.guide 1
scoreboard players operation #gsl_enter_the_vault dw.guide = #gs_enter_the_vault dw.guide
execute store success score #gs_enter_the_cistern dw.guide if score #party dw.qa_long_hall matches 1 if score #party dw.o_enter_the_vault matches 1 unless score #party dw.o_enter_the_cistern matches 1
execute if score #party dw.o_enter_the_cistern matches 1 run scoreboard players set #gs_enter_the_cistern dw.guide 2
execute unless score #gs_enter_the_cistern dw.guide = #gsl_enter_the_cistern dw.guide run scoreboard players add #epoch dw.guide 1
scoreboard players operation #gsl_enter_the_cistern dw.guide = #gs_enter_the_cistern dw.guide
execute store success score #gs_climb_to_the_ledge dw.guide if score #party dw.qa_long_hall matches 1 if score #party dw.o_enter_the_cistern matches 1 unless score #party dw.o_climb_to_the_ledge matches 1
execute if score #party dw.o_climb_to_the_ledge matches 1 run scoreboard players set #gs_climb_to_the_ledge dw.guide 2
execute unless score #gs_climb_to_the_ledge dw.guide = #gsl_climb_to_the_ledge dw.guide run scoreboard players add #epoch dw.guide 1
scoreboard players operation #gsl_climb_to_the_ledge dw.guide = #gs_climb_to_the_ledge dw.guide
execute store success score #gs_walk_the_culvert dw.guide if score #party dw.qa_long_hall matches 1 if score #party dw.o_climb_to_the_ledge matches 1 unless score #party dw.o_walk_the_culvert matches 1
execute if score #party dw.o_walk_the_culvert matches 1 run scoreboard players set #gs_walk_the_culvert dw.guide 2
execute unless score #gs_walk_the_culvert dw.guide = #gsl_walk_the_culvert dw.guide run scoreboard players add #epoch dw.guide 1
scoreboard players operation #gsl_walk_the_culvert dw.guide = #gs_walk_the_culvert dw.guide
scoreboard players add #gclock dw.guide 1
execute if score #gclock dw.guide matches 20.. run scoreboard players set #gclock dw.guide 0
