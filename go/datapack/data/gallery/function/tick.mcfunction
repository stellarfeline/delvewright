function gallery:condition_tick
function gallery:lethal_east_pit_caught
function gallery:lethal_works_pen_caught
execute if score #init dw.sys matches 1 if score #placed dw.sys matches 0 run function gallery:place_all
execute if score #init dw.sys matches 1 if score #placed dw.sys matches 0 run function gallery:place_verify
execute if score #placed dw.sys matches 1 as @a[tag=!dw_joined] run function gallery:join_place
execute unless score #cs_live dw.sys matches 1.. as @a[tag=dw_cutscene] unless score @s dw.rwait matches 1.. run function gallery:cs_repair
function gallery:cs_unpaint_tick
execute as @a[tag=!dw_state] run function gallery:state_seed
execute as @a run function gallery:class_arm
scoreboard players enable @a dw.dlg_curator
scoreboard players enable @a dw.dlg_warden
scoreboard players enable @a dw.dlg_factor
scoreboard players enable @a dw.dlg_marshal
scoreboard players enable @a dw.dlg_copyist
scoreboard players enable @a dw.dlg_groom
scoreboard players enable @a dw.i_press_the_case
scoreboard players enable @a dw.i_lay_an_emerald
scoreboard players enable @a dw.i_open_the_bay_door
scoreboard players enable @a dw.i_lift_the_lid
scoreboard players enable @a dw.i_lay_the_toll
scoreboard players enable @a dw.i_row_the_basin
scoreboard players enable @a[scores={dw.classed=1}] dw.cpick
execute as @a unless score @s dw.classed matches 1 unless score @s dw.dlg_shown matches 1 run function gallery:show_class
execute as @a[scores={dw.class=1}] unless score @s dw.classed matches 1 run function gallery:class_apply_wanderer
execute as @a[scores={dw.class=2}] unless score @s dw.classed matches 1 run function gallery:class_apply_warder
execute as @a[scores={dw.dlg_curator=1}] run function gallery:dlg_curator_1
execute as @a[scores={dw.dlg_curator=2}] run function gallery:dlg_curator_2
execute as @a[scores={dw.dlg_curator=3}] run function gallery:dlg_curator_3
execute as @a[scores={dw.dlg_curator=4}] run function gallery:dlg_curator_4
execute as @a[scores={dw.dlg_warden=1}] run function gallery:dlg_warden_1
execute as @a[scores={dw.dlg_factor=1}] run function gallery:dlg_factor_1
execute as @a[scores={dw.dlg_marshal=1}] run function gallery:dlg_marshal_1
execute as @a[scores={dw.dlg_marshal=2}] run function gallery:dlg_marshal_2
execute as @a[scores={dw.dlg_marshal=3}] run function gallery:dlg_marshal_3
execute as @a[scores={dw.dlg_copyist=1}] run function gallery:dlg_copyist_1
execute as @a[scores={dw.dlg_groom=1}] run function gallery:dlg_groom_1
execute if score #party dw.qa_near_hall matches 1 unless score #party dw.mode matches 1 unless score #party dw.f_hall_sealed matches 1 if score #party dw.s_labels_read matches ..9 unless score #party dw.f_hall_sealed matches 1 unless score #party dw.o_hear_the_curator matches 1 unless score #party dw.ann_hear_the_curator matches 1 run function gallery:announce_o_hear_the_curator
execute if score #party dw.qa_near_hall matches 1 unless score #party dw.mode matches 1 if score #party dw.o_hear_the_curator matches 1 unless score #party dw.f_hall_sealed matches 1 if score #party dw.s_labels_read matches ..9 unless score #party dw.f_hall_sealed matches 1 unless score #party dw.o_press_the_case matches 1 unless score #party dw.ann_press_the_case matches 1 run function gallery:announce_o_press_the_case
execute if score #party dw.qa_near_hall matches 1 unless score #party dw.mode matches 1 if score #party dw.o_press_the_case matches 1 unless score #party dw.f_hall_sealed matches 1 if score #party dw.s_labels_read matches ..9 unless score #party dw.f_hall_sealed matches 1 unless score #party dw.o_take_the_emeralds matches 1 unless score #party dw.ann_take_the_emeralds matches 1 run function gallery:announce_o_take_the_emeralds
execute if score #party dw.qa_near_hall matches 1 unless score #party dw.mode matches 1 if score #party dw.o_take_the_emeralds matches 1 if score #party dw.f_sentinel_sunk matches 1 if score #party dw.f_valves_turned matches 1 unless score #party dw.f_hall_sealed matches 1 if score #party dw.s_labels_read matches ..9 unless score #party dw.f_hall_sealed matches 1 unless score #party dw.o_reach_the_counter matches 1 unless score #party dw.ann_reach_the_counter matches 1 run function gallery:announce_o_reach_the_counter
execute if score #party dw.qa_near_hall matches 1 unless score #party dw.mode matches 1 if score #party dw.o_reach_the_counter matches 1 unless score #party dw.f_hall_sealed matches 1 if score #party dw.s_labels_read matches ..9 unless score #party dw.o_lay_an_emerald matches 1 unless score #party dw.ann_lay_an_emerald matches 1 run function gallery:announce_o_lay_an_emerald
execute if score #party dw.qa_near_hall matches 1 unless score #party dw.mode matches 1 if score #party dw.o_take_the_emeralds matches 1 if score #party dw.f_mark_struck matches 1 unless score #party dw.f_hall_sealed matches 1 unless score #party dw.o_take_the_seal matches 1 unless score #party dw.ann_take_the_seal matches 1 run function gallery:announce_o_take_the_seal
execute if score #party dw.qa_near_hall matches 1 unless score #party dw.mode matches 1 if score #party dw.o_take_the_emeralds matches 1 if score #party dw.f_mark_struck matches 1 unless score #party dw.f_hall_sealed matches 1 unless score #party dw.o_take_the_second_seal matches 1 unless score #party dw.ann_take_the_second_seal matches 1 run function gallery:announce_o_take_the_second_seal
execute if score #party dw.qa_near_hall matches 1 unless score #party dw.mode matches 1 if score #party dw.o_take_the_seal matches 1 unless score #party dw.f_hall_sealed matches 1 if score #party dw.s_labels_read matches ..9 unless score #party dw.f_hall_sealed matches 1 unless score #party dw.o_raise_the_seal matches 1 unless score #party dw.ann_raise_the_seal matches 1 run function gallery:announce_o_raise_the_seal
execute if score #party dw.qa_far_hall matches 1 unless score #party dw.mode matches 1 if score #party dw.o_back_in_the_hall matches 1 unless score #party dw.f_hall_sealed matches 1 unless score #party dw.o_answer_the_marshal matches 1 unless score #party dw.ann_answer_the_marshal matches 1 run function gallery:announce_o_answer_the_marshal
execute if score #party dw.qa_far_hall matches 1 unless score #party dw.mode matches 1 if score #party dw.o_answer_the_marshal matches 1 unless score #party dw.f_hall_sealed matches 1 if score #party dw.s_labels_read matches ..9 if score #party dw.s_labels_read matches ..9 unless score #party dw.o_clear_the_muster matches 1 unless score #party dw.ann_clear_the_muster matches 1 run function gallery:announce_o_clear_the_muster
execute if score #party dw.qa_far_hall matches 1 unless score #party dw.mode matches 1 if score #party dw.o_clear_the_muster matches 1 if score #party dw.f_muster_cleared matches 1 unless score #party dw.f_hall_sealed matches 1 if score #party dw.s_labels_read matches ..9 unless score #party dw.o_take_the_bone matches 1 unless score #party dw.ann_take_the_bone matches 1 run function gallery:announce_o_take_the_bone
execute if score #party dw.qa_far_hall matches 1 unless score #party dw.mode matches 1 if score #party dw.o_walk_the_long_gallery matches 1 if score #party dw.f_muster_cleared matches 1 if score #party dw.f_treads_held matches 1 unless score #party dw.f_hall_sealed matches 1 unless score #party dw.o_climb_the_loft matches 1 unless score #party dw.x_climb_the_loft matches 1 unless score #party dw.of_climb_the_loft matches 1 unless score #party dw.ann_climb_the_loft matches 1 run function gallery:announce_o_climb_the_loft
execute if score #party dw.qa_far_hall matches 1 unless score #party dw.mode matches 1 if score #party dw.os_climb_the_loft matches 1 if score #party dw.f_muster_cleared matches 1 unless score #party dw.o_board_the_ferry matches 1 unless score #party dw.ann_board_the_ferry matches 1 run function gallery:announce_o_board_the_ferry
execute if score #party dw.qa_far_hall matches 1 unless score #party dw.mode matches 1 if score #party dw.o_board_the_ferry matches 1 if score #party dw.f_muster_cleared matches 1 unless score #party dw.o_cross_the_strait matches 1 unless score #party dw.ann_cross_the_strait matches 1 run function gallery:announce_o_cross_the_strait
execute if score #party dw.qa_far_hall matches 1 unless score #party dw.mode matches 1 if score #party dw.o_cross_the_strait matches 1 if score #party dw.f_muster_cleared matches 1 unless score #party dw.o_climb_onto_the_cabin matches 1 unless score #party dw.ann_climb_onto_the_cabin matches 1 run function gallery:announce_o_climb_onto_the_cabin
execute if score #party dw.qa_far_hall matches 1 unless score #party dw.mode matches 1 if score #party dw.o_take_the_bone matches 1 if score #party dw.f_muster_cleared matches 1 unless score #party dw.f_hall_sealed matches 1 unless score #party dw.o_walk_the_long_gallery matches 1 unless score #party dw.ann_walk_the_long_gallery matches 1 run function gallery:announce_o_walk_the_long_gallery
execute if score #party dw.qa_far_hall matches 1 unless score #party dw.mode matches 1 unless score #party dw.o_back_in_the_hall matches 1 unless score #party dw.ann_back_in_the_hall matches 1 run function gallery:announce_o_back_in_the_hall
execute if score #party dw.qa_far_hall matches 1 unless score #party dw.mode matches 1 if score #party dw.o_clear_the_muster matches 1 if score #party dw.f_hall_open matches 1 unless score #party dw.f_hall_sealed matches 1 if score #party dw.s_labels_read matches ..9 if score #party dw.s_labels_read matches ..9 unless score #party dw.o_hear_the_hall_fall_quiet matches 1 unless score #party dw.ann_hear_the_hall_fall_quiet matches 1 run function gallery:announce_o_hear_the_hall_fall_quiet
execute if score #party dw.qa_the_reliquary matches 1 unless score #party dw.mode matches 1 unless score #party dw.o_look_in_the_east_bay matches 1 unless score #party dw.ann_look_in_the_east_bay matches 1 run function gallery:announce_o_look_in_the_east_bay
execute if score #party dw.qa_the_reliquary matches 1 unless score #party dw.mode matches 1 if score #party dw.f_count_reached matches 1 unless score #party dw.o_look_in_the_west_bay matches 1 unless score #party dw.ann_look_in_the_west_bay matches 1 run function gallery:announce_o_look_in_the_west_bay
execute if score #party dw.qa_the_reliquary matches 1 unless score #party dw.mode matches 1 if score #party dw.o_look_in_the_east_bay matches 1 if score #party dw.o_look_in_the_west_bay matches 1 unless score #party dw.o_look_into_the_well matches 1 unless score #party dw.ann_look_into_the_well matches 1 run function gallery:announce_o_look_into_the_well
execute if score #party dw.qa_the_reliquary matches 1 unless score #party dw.mode matches 1 if score #party dw.o_look_in_the_east_bay matches 1 unless score #party dw.o_open_the_bay_door matches 1 unless score #party dw.ann_open_the_bay_door matches 1 run function gallery:announce_o_open_the_bay_door
execute if score #party dw.qa_the_reliquary matches 1 unless score #party dw.mode matches 1 if score #party dw.o_open_the_bay_door matches 1 unless score #party dw.o_stand_at_the_arrival matches 1 unless score #party dw.os_stand_at_the_arrival matches 1 unless score #party dw.ann_stand_at_the_arrival matches 1 run function gallery:announce_o_stand_at_the_arrival
execute if score #party dw.qa_the_reliquary matches 1 unless score #party dw.mode matches 1 if score #party dw.o_open_the_bay_door matches 1 unless score #party dw.o_stand_at_the_vantage matches 1 unless score #party dw.os_stand_at_the_vantage matches 1 unless score #party dw.ann_stand_at_the_vantage matches 1 run function gallery:announce_o_stand_at_the_vantage
execute if score #party dw.qa_the_reliquary matches 1 unless score #party dw.mode matches 1 if score #party dw.o_open_the_bay_door matches 1 if score #q_lift_the_lid_0 dw.sys matches 1.. unless score #party dw.o_lift_the_lid matches 1 unless score #party dw.ann_lift_the_lid matches 1 run function gallery:announce_o_lift_the_lid
execute if score #party dw.qa_the_reliquary matches 1 unless score #party dw.mode matches 1 if score #party dw.o_look_in_the_east_bay matches 1 unless score #party dw.o_scoop_the_axolotl matches 1 unless score #party dw.ann_scoop_the_axolotl matches 1 run function gallery:announce_o_scoop_the_axolotl
execute if score #party dw.qa_long_hall matches 1 if score #party dw.o_arrive_at_the_porch matches 1 unless score #party dw.o_reach_the_hall_end matches 1 unless score #party dw.ann_reach_the_hall_end matches 1 run function gallery:announce_o_reach_the_hall_end
execute if score #party dw.qa_long_hall matches 1 if score #party dw.o_reach_the_hall_end matches 1 unless score #party dw.o_catch_the_hen matches 1 unless score #party dw.ann_catch_the_hen matches 1 run function gallery:announce_o_catch_the_hen
execute if score #party dw.qa_long_hall matches 1 if score #party dw.o_catch_the_hen matches 1 unless score #party dw.o_ride_clover matches 1 unless score #party dw.ann_ride_clover matches 1 run function gallery:announce_o_ride_clover
execute if score #party dw.qa_long_hall matches 1 if score #party dw.o_ride_clover matches 1 unless score #party dw.o_fish_off_the_slip matches 1 unless score #party dw.ann_fish_off_the_slip matches 1 run function gallery:announce_o_fish_off_the_slip
execute if score #party dw.qa_long_hall matches 1 if score #party dw.o_fish_off_the_slip matches 1 unless score #party dw.o_lay_the_toll matches 1 unless score #party dw.ann_lay_the_toll matches 1 run function gallery:announce_o_lay_the_toll
execute if score #party dw.qa_long_hall matches 1 if score #party dw.o_lay_the_toll matches 1 unless score #party dw.o_row_the_basin matches 1 unless score #party dw.ann_row_the_basin matches 1 run function gallery:announce_o_row_the_basin
execute if score #party dw.qa_long_hall matches 1 if score #party dw.o_row_the_basin matches 1 unless score #party dw.o_open_the_crate matches 1 unless score #party dw.ann_open_the_crate matches 1 run function gallery:announce_o_open_the_crate
execute if score #party dw.qa_long_hall matches 1 if score #party dw.o_open_the_crate matches 1 unless score #party dw.o_ask_the_groom matches 1 unless score #party dw.ann_ask_the_groom matches 1 run function gallery:announce_o_ask_the_groom
execute if score #party dw.qa_long_hall matches 1 if score #party dw.o_ride_the_line matches 1 unless score #party dw.o_land_the_spark matches 1 unless score #party dw.ann_land_the_spark matches 1 run function gallery:announce_o_land_the_spark
execute if score #party dw.qa_long_hall matches 1 if score #party dw.o_land_the_spark matches 1 unless score #party dw.o_enter_the_works matches 1 unless score #party dw.ann_enter_the_works matches 1 run function gallery:announce_o_enter_the_works
execute if score #party dw.qa_long_hall matches 1 if score #party dw.o_enter_the_works matches 1 unless score #party dw.o_hit_the_target matches 1 unless score #party dw.ann_hit_the_target matches 1 run function gallery:announce_o_hit_the_target
execute if score #party dw.qa_long_hall matches 1 if score #party dw.o_hit_the_target matches 1 unless score #party dw.o_stand_on_the_plate matches 1 unless score #party dw.ann_stand_on_the_plate matches 1 run function gallery:announce_o_stand_on_the_plate
execute if score #party dw.qa_long_hall matches 1 if score #party dw.o_stand_on_the_plate matches 1 unless score #party dw.o_throw_the_levers matches 1 unless score #party dw.ann_throw_the_levers matches 1 run function gallery:announce_o_throw_the_levers
execute if score #party dw.qa_long_hall matches 1 if score #party dw.o_throw_the_levers matches 1 unless score #party dw.o_enter_the_vault matches 1 unless score #party dw.ann_enter_the_vault matches 1 run function gallery:announce_o_enter_the_vault
execute if score #party dw.qa_long_hall matches 1 if score #party dw.o_enter_the_vault matches 1 unless score #party dw.o_enter_the_cistern matches 1 unless score #party dw.ann_enter_the_cistern matches 1 run function gallery:announce_o_enter_the_cistern
execute if score #party dw.qa_long_hall matches 1 if score #party dw.o_enter_the_cistern matches 1 unless score #party dw.o_climb_to_the_ledge matches 1 unless score #party dw.ann_climb_to_the_ledge matches 1 run function gallery:announce_o_climb_to_the_ledge
execute if score #party dw.qa_long_hall matches 1 if score #party dw.o_climb_to_the_ledge matches 1 unless score #party dw.o_walk_the_culvert matches 1 unless score #party dw.ann_walk_the_culvert matches 1 run function gallery:announce_o_walk_the_culvert
execute if score #party dw.qa_near_hall matches 1 unless score #party dw.mode matches 1 if score #party dw.o_press_the_case matches 1 unless score #party dw.f_hall_sealed matches 1 if score #party dw.s_labels_read matches ..9 unless score #party dw.f_hall_sealed matches 1 unless score #party dw.o_take_the_emeralds matches 1 unless score #act_take_the_emeralds dw.sys matches 1 run function gallery:activate_o_take_the_emeralds
execute if score #party dw.qa_near_hall matches 1 unless score #party dw.mode matches 1 if score #party dw.o_take_the_emeralds matches 1 if score #party dw.f_mark_struck matches 1 unless score #party dw.f_hall_sealed matches 1 unless score #party dw.o_take_the_seal matches 1 unless score #act_take_the_seal dw.sys matches 1 run function gallery:activate_o_take_the_seal
execute if score #party dw.qa_near_hall matches 1 unless score #party dw.mode matches 1 if score #party dw.o_take_the_emeralds matches 1 if score #party dw.f_mark_struck matches 1 unless score #party dw.f_hall_sealed matches 1 unless score #party dw.o_take_the_second_seal matches 1 unless score #act_take_the_second_seal dw.sys matches 1 run function gallery:activate_o_take_the_second_seal
execute if score #party dw.qa_far_hall matches 1 unless score #party dw.mode matches 1 if score #party dw.o_walk_the_long_gallery matches 1 if score #party dw.f_muster_cleared matches 1 if score #party dw.f_treads_held matches 1 unless score #party dw.f_hall_sealed matches 1 unless score #party dw.o_climb_the_loft matches 1 unless score #party dw.x_climb_the_loft matches 1 unless score #party dw.of_climb_the_loft matches 1 unless score #act_climb_the_loft dw.sys matches 1 run function gallery:activate_o_climb_the_loft
execute if score #party dw.qa_the_reliquary matches 1 unless score #party dw.mode matches 1 if score #party dw.o_look_in_the_east_bay matches 1 unless score #party dw.o_open_the_bay_door matches 1 unless score #act_open_the_bay_door dw.sys matches 1 run function gallery:activate_o_open_the_bay_door
execute if score #party dw.qa_the_reliquary matches 1 unless score #party dw.mode matches 1 if score #party dw.o_open_the_bay_door matches 1 if score #q_lift_the_lid_0 dw.sys matches 1.. unless score #party dw.o_lift_the_lid matches 1 unless score #act_lift_the_lid dw.sys matches 1 run function gallery:activate_o_lift_the_lid
execute if score #party dw.qa_the_reliquary matches 1 unless score #party dw.mode matches 1 if score #party dw.o_look_in_the_east_bay matches 1 unless score #party dw.o_scoop_the_axolotl matches 1 unless score #act_scoop_the_axolotl dw.sys matches 1 run function gallery:activate_o_scoop_the_axolotl
execute if score #party dw.qa_long_hall matches 1 if score #party dw.o_lay_the_toll matches 1 unless score #party dw.o_row_the_basin matches 1 unless score #act_row_the_basin dw.sys matches 1 run function gallery:activate_o_row_the_basin
execute if score #party dw.qa_long_hall matches 1 if score #party dw.o_row_the_basin matches 1 unless score #party dw.o_open_the_crate matches 1 unless score #act_open_the_crate dw.sys matches 1 run function gallery:activate_o_open_the_crate
execute store result score #wlive dw.sys if entity @e[tag=dw_wave_muster,nbt=!{Health:0.0f}]
execute if score #muster dw.wave matches 1.. run scoreboard players operation #muster dw.wave = #wlive dw.sys
execute store result score #wlive dw.sys if entity @e[tag=dw_wave_lane,nbt=!{Health:0.0f}]
execute if score #lane dw.wave matches 1.. run scoreboard players operation #lane dw.wave = #wlive dw.sys
execute store result score #wlive dw.sys if entity @e[tag=dw_wave_edge,nbt=!{Health:0.0f}]
execute if score #edge dw.wave matches 1.. run scoreboard players operation #edge dw.wave = #wlive dw.sys
execute store result score #wlive dw.sys if entity @e[tag=dw_wave_yard_hen,nbt=!{Health:0.0f}]
execute if score #yard_hen dw.wave matches 1.. run scoreboard players operation #yard_hen dw.wave = #wlive dw.sys
execute store result score #wlive dw.sys if entity @e[tag=dw_wave_loft_bat,nbt=!{Health:0.0f}]
execute if score #loft_bat dw.wave matches 1.. run scoreboard players operation #loft_bat dw.wave = #wlive dw.sys
execute as @a[scores={dw.i_press_the_case=1..}] if score #party dw.qa_near_hall matches 1 unless score #party dw.mode matches 1 if score #party dw.o_hear_the_curator matches 1 unless score #party dw.f_hall_sealed matches 1 if score #party dw.s_labels_read matches ..9 unless score #party dw.f_hall_sealed matches 1 unless score #party dw.o_press_the_case matches 1 if items entity @s weapon.mainhand minecraft:iron_pickaxe run function gallery:complete_o_press_the_case
execute as @a[scores={dw.i_press_the_case=1..}] run scoreboard players reset @s dw.i_press_the_case
scoreboard players set #hold dw.sys 0
execute as @a if score #party dw.qa_near_hall matches 1 unless score #party dw.mode matches 1 if score #party dw.o_press_the_case matches 1 unless score #party dw.f_hall_sealed matches 1 if score #party dw.s_labels_read matches ..9 unless score #party dw.f_hall_sealed matches 1 unless score #party dw.o_take_the_emeralds matches 1 store result score @s dw.hold if items entity @s container.* minecraft:emerald[custom_data~{dw_collect:"obj/take-the-emeralds"}]
execute as @a if score #party dw.qa_near_hall matches 1 unless score #party dw.mode matches 1 if score #party dw.o_press_the_case matches 1 unless score #party dw.f_hall_sealed matches 1 if score #party dw.s_labels_read matches ..9 unless score #party dw.f_hall_sealed matches 1 unless score #party dw.o_take_the_emeralds matches 1 run scoreboard players operation #hold dw.sys += @s dw.hold
execute as @a if score #party dw.qa_near_hall matches 1 unless score #party dw.mode matches 1 if score #party dw.o_press_the_case matches 1 unless score #party dw.f_hall_sealed matches 1 if score #party dw.s_labels_read matches ..9 unless score #party dw.f_hall_sealed matches 1 unless score #party dw.o_take_the_emeralds matches 1 if score @s dw.hold matches 1.. if score #hold dw.sys matches 4.. run function gallery:complete_o_take_the_emeralds
execute as @a if score #party dw.qa_near_hall matches 1 unless score #party dw.mode matches 1 if score #party dw.o_take_the_emeralds matches 1 if score #party dw.f_sentinel_sunk matches 1 if score #party dw.f_valves_turned matches 1 unless score #party dw.f_hall_sealed matches 1 if score #party dw.s_labels_read matches ..9 unless score #party dw.f_hall_sealed matches 1 unless score #party dw.o_reach_the_counter matches 1 if entity @s[x=21,dx=4,y=65,dy=4,z=7,dz=4] run function gallery:complete_o_reach_the_counter
execute as @a[scores={dw.i_lay_an_emerald=1..}] if score #party dw.qa_near_hall matches 1 unless score #party dw.mode matches 1 if score #party dw.o_reach_the_counter matches 1 unless score #party dw.f_hall_sealed matches 1 if score #party dw.s_labels_read matches ..9 unless score #party dw.o_lay_an_emerald matches 1 if items entity @s weapon.mainhand minecraft:emerald run function gallery:complete_o_lay_an_emerald
execute as @a[scores={dw.i_lay_an_emerald=1..}] run scoreboard players reset @s dw.i_lay_an_emerald
scoreboard players set #hold dw.sys 0
execute as @a if score #party dw.qa_near_hall matches 1 unless score #party dw.mode matches 1 if score #party dw.o_take_the_emeralds matches 1 if score #party dw.f_mark_struck matches 1 unless score #party dw.f_hall_sealed matches 1 unless score #party dw.o_take_the_seal matches 1 store result score @s dw.hold if items entity @s container.* minecraft:paper[custom_data~{dw_collect:"obj/take-the-seal"}]
execute as @a if score #party dw.qa_near_hall matches 1 unless score #party dw.mode matches 1 if score #party dw.o_take_the_emeralds matches 1 if score #party dw.f_mark_struck matches 1 unless score #party dw.f_hall_sealed matches 1 unless score #party dw.o_take_the_seal matches 1 run scoreboard players operation #hold dw.sys += @s dw.hold
execute as @a if score #party dw.qa_near_hall matches 1 unless score #party dw.mode matches 1 if score #party dw.o_take_the_emeralds matches 1 if score #party dw.f_mark_struck matches 1 unless score #party dw.f_hall_sealed matches 1 unless score #party dw.o_take_the_seal matches 1 if score @s dw.hold matches 1.. if score #hold dw.sys matches 1.. run function gallery:complete_o_take_the_seal
scoreboard players set #hold dw.sys 0
execute as @a if score #party dw.qa_near_hall matches 1 unless score #party dw.mode matches 1 if score #party dw.o_take_the_emeralds matches 1 if score #party dw.f_mark_struck matches 1 unless score #party dw.f_hall_sealed matches 1 unless score #party dw.o_take_the_second_seal matches 1 store result score @s dw.hold if items entity @s container.* minecraft:paper[custom_data~{dw_collect:"obj/take-the-second-seal"}]
execute as @a if score #party dw.qa_near_hall matches 1 unless score #party dw.mode matches 1 if score #party dw.o_take_the_emeralds matches 1 if score #party dw.f_mark_struck matches 1 unless score #party dw.f_hall_sealed matches 1 unless score #party dw.o_take_the_second_seal matches 1 run scoreboard players operation #hold dw.sys += @s dw.hold
execute as @a if score #party dw.qa_near_hall matches 1 unless score #party dw.mode matches 1 if score #party dw.o_take_the_emeralds matches 1 if score #party dw.f_mark_struck matches 1 unless score #party dw.f_hall_sealed matches 1 unless score #party dw.o_take_the_second_seal matches 1 if score @s dw.hold matches 1.. if score #hold dw.sys matches 1.. run function gallery:complete_o_take_the_second_seal
execute as @a if score #party dw.qa_near_hall matches 1 unless score #party dw.mode matches 1 if score #party dw.o_take_the_seal matches 1 unless score #party dw.f_hall_sealed matches 1 if score #party dw.s_labels_read matches ..9 unless score #party dw.f_hall_sealed matches 1 unless score #party dw.o_raise_the_seal matches 1 if score @s dw.c_seal_raised_in_the_hall matches 1 run function gallery:complete_o_raise_the_seal
execute as @a if score #party dw.qa_the_reliquary matches 1 unless score #party dw.mode matches 1 unless score #party dw.o_look_in_the_east_bay matches 1 if entity @s[x=22,dx=6,y=64,dy=6,z=19,dz=6] run function gallery:complete_o_look_in_the_east_bay
execute as @a if score #party dw.qa_the_reliquary matches 1 unless score #party dw.mode matches 1 if score #party dw.f_count_reached matches 1 unless score #party dw.o_look_in_the_west_bay matches 1 if entity @s[x=4,dx=2,y=66,dy=2,z=21,dz=2] run function gallery:complete_o_look_in_the_west_bay
execute as @a if score #party dw.qa_the_reliquary matches 1 unless score #party dw.mode matches 1 if score #party dw.o_look_in_the_east_bay matches 1 if score #party dw.o_look_in_the_west_bay matches 1 unless score #party dw.o_look_into_the_well matches 1 if entity @s[x=-1,dx=6,y=64,dy=6,z=0,dz=6] run function gallery:complete_o_look_into_the_well
execute as @a[scores={dw.i_open_the_bay_door=1..}] if score #party dw.qa_the_reliquary matches 1 unless score #party dw.mode matches 1 if score #party dw.o_look_in_the_east_bay matches 1 if score #party dw.s_bay_knocks matches 2.. unless score #party dw.o_open_the_bay_door matches 1 run function gallery:complete_o_open_the_bay_door
execute as @a[scores={dw.i_open_the_bay_door=1..}] run scoreboard players reset @s dw.i_open_the_bay_door
execute as @a if score #party dw.qa_the_reliquary matches 1 unless score #party dw.mode matches 1 if score #party dw.o_open_the_bay_door matches 1 unless score #party dw.o_stand_at_the_arrival matches 1 unless score #party dw.os_stand_at_the_arrival matches 1 if entity @s[x=14,dx=2,y=66,dy=2,z=1,dz=2] run function gallery:complete_o_stand_at_the_arrival
execute as @a if score #party dw.qa_the_reliquary matches 1 unless score #party dw.mode matches 1 if score #party dw.o_open_the_bay_door matches 1 unless score #party dw.o_stand_at_the_vantage matches 1 unless score #party dw.os_stand_at_the_vantage matches 1 if entity @s[x=14,dx=2,y=66,dy=2,z=26,dz=2] run function gallery:complete_o_stand_at_the_vantage
execute as @a[scores={dw.i_lift_the_lid=1..}] if score #party dw.qa_the_reliquary matches 1 unless score #party dw.mode matches 1 if score #party dw.o_open_the_bay_door matches 1 if score #q_lift_the_lid_0 dw.sys matches 1.. unless score #party dw.o_lift_the_lid matches 1 run function gallery:complete_o_lift_the_lid
execute as @a[scores={dw.i_lift_the_lid=1..}] run scoreboard players reset @s dw.i_lift_the_lid
scoreboard players set #hold dw.sys 0
execute as @a if score #party dw.qa_the_reliquary matches 1 unless score #party dw.mode matches 1 if score #party dw.o_look_in_the_east_bay matches 1 unless score #party dw.o_scoop_the_axolotl matches 1 store result score @s dw.hold if items entity @s container.* minecraft:axolotl_bucket
execute as @a if score #party dw.qa_the_reliquary matches 1 unless score #party dw.mode matches 1 if score #party dw.o_look_in_the_east_bay matches 1 unless score #party dw.o_scoop_the_axolotl matches 1 run scoreboard players operation #hold dw.sys += @s dw.hold
execute as @a if score #party dw.qa_the_reliquary matches 1 unless score #party dw.mode matches 1 if score #party dw.o_look_in_the_east_bay matches 1 unless score #party dw.o_scoop_the_axolotl matches 1 if score @s dw.hold matches 1.. if score #hold dw.sys matches 1.. run function gallery:complete_o_scoop_the_axolotl
execute as @a if score #party dw.qa_long_hall matches 1 unless score #party dw.o_arrive_at_the_porch matches 1 if entity @s[x=515,dx=4,y=63,dy=4,z=2,dz=4] run function gallery:complete_o_arrive_at_the_porch
execute as @a if score #party dw.qa_long_hall matches 1 if score #party dw.o_arrive_at_the_porch matches 1 unless score #party dw.o_reach_the_hall_end matches 1 if entity @s[x=515,dx=4,y=63,dy=4,z=131,dz=4] run function gallery:complete_o_reach_the_hall_end
execute as @a if score #party dw.qa_long_hall matches 1 if score #party dw.o_reach_the_hall_end matches 1 if score #rfin_up_the_lane dw.sys matches 1 unless score #party dw.o_catch_the_hen matches 1 if score #yard_hen dw.wave matches ..0 run function gallery:complete_o_catch_the_hen
scoreboard players set #hold dw.sys 0
execute as @a if score #party dw.qa_long_hall matches 1 if score #party dw.o_catch_the_hen matches 1 if score #rfin_round_the_paddock dw.sys matches 1 unless score #party dw.o_ride_clover matches 1 store result score @s dw.hold if items entity @s container.* minecraft:feather
execute as @a if score #party dw.qa_long_hall matches 1 if score #party dw.o_catch_the_hen matches 1 if score #rfin_round_the_paddock dw.sys matches 1 unless score #party dw.o_ride_clover matches 1 run scoreboard players operation #hold dw.sys += @s dw.hold
execute as @a if score #party dw.qa_long_hall matches 1 if score #party dw.o_catch_the_hen matches 1 if score #rfin_round_the_paddock dw.sys matches 1 unless score #party dw.o_ride_clover matches 1 if score @s dw.hold matches 1.. if score #hold dw.sys matches 1.. run function gallery:complete_o_ride_clover
scoreboard players set #hold dw.sys 0
execute as @a if score #party dw.qa_long_hall matches 1 if score #party dw.o_ride_clover matches 1 unless score #party dw.o_fish_off_the_slip matches 1 store result score @s dw.hold if items entity @s container.* minecraft:salmon
execute as @a if score #party dw.qa_long_hall matches 1 if score #party dw.o_ride_clover matches 1 unless score #party dw.o_fish_off_the_slip matches 1 run scoreboard players operation #hold dw.sys += @s dw.hold
execute as @a if score #party dw.qa_long_hall matches 1 if score #party dw.o_ride_clover matches 1 unless score #party dw.o_fish_off_the_slip matches 1 if score @s dw.hold matches 1.. if score #hold dw.sys matches 2.. run function gallery:complete_o_fish_off_the_slip
execute as @a[scores={dw.i_lay_the_toll=1..}] if score #party dw.qa_long_hall matches 1 if score #party dw.o_fish_off_the_slip matches 1 unless score #party dw.o_lay_the_toll matches 1 if items entity @s weapon.mainhand minecraft:salmon run function gallery:complete_o_lay_the_toll
execute as @a[scores={dw.i_lay_the_toll=1..}] run scoreboard players reset @s dw.i_lay_the_toll
execute as @a[scores={dw.i_row_the_basin=1..}] if score #party dw.qa_long_hall matches 1 if score #party dw.o_lay_the_toll matches 1 if score #rfin_down_the_basin dw.sys matches 1 unless score #party dw.o_row_the_basin matches 1 run function gallery:complete_o_row_the_basin
execute as @a[scores={dw.i_row_the_basin=1..}] run scoreboard players reset @s dw.i_row_the_basin
scoreboard players set #hold dw.sys 0
execute as @a if score #party dw.qa_long_hall matches 1 if score #party dw.o_row_the_basin matches 1 unless score #party dw.o_open_the_crate matches 1 store result score @s dw.hold if items entity @s container.* minecraft:cod[custom_data~{dw_collect:"obj/open-the-crate"}]
execute as @a if score #party dw.qa_long_hall matches 1 if score #party dw.o_row_the_basin matches 1 unless score #party dw.o_open_the_crate matches 1 run scoreboard players operation #hold dw.sys += @s dw.hold
execute as @a if score #party dw.qa_long_hall matches 1 if score #party dw.o_row_the_basin matches 1 unless score #party dw.o_open_the_crate matches 1 if score @s dw.hold matches 1.. if score #hold dw.sys matches 1.. run function gallery:complete_o_open_the_crate
execute as @a if score #party dw.qa_long_hall matches 1 if score #party dw.o_ask_the_groom matches 1 if score #rfin_along_the_line dw.sys matches 1 unless score #party dw.o_ride_the_line matches 1 run function gallery:complete_o_ride_the_line
execute as @a if score #party dw.qa_long_hall matches 1 if score #party dw.o_ride_the_line matches 1 unless score #party dw.o_land_the_spark matches 1 if score #party dw.c_spark_landed matches 1 run function gallery:complete_o_land_the_spark
execute as @a if score #party dw.qa_long_hall matches 1 if score #party dw.o_land_the_spark matches 1 unless score #party dw.o_enter_the_works matches 1 if entity @s[x=516,dx=2,y=64,dy=2,z=165,dz=2] run function gallery:complete_o_enter_the_works
execute as @a if score #party dw.qa_long_hall matches 1 if score #party dw.o_enter_the_works matches 1 unless score #party dw.o_hit_the_target matches 1 if score #party dw.c_works_target_hit matches 1 run function gallery:complete_o_hit_the_target
execute as @a if score #party dw.qa_long_hall matches 1 if score #party dw.o_hit_the_target matches 1 unless score #party dw.o_stand_on_the_plate matches 1 if score #party dw.c_works_plate_pressed matches 1 run function gallery:complete_o_stand_on_the_plate
execute as @a if score #party dw.qa_long_hall matches 1 if score #party dw.o_stand_on_the_plate matches 1 unless score #party dw.o_throw_the_levers matches 1 if score #party dw.c_works_levers matches 1 run function gallery:complete_o_throw_the_levers
execute as @a if score #party dw.qa_long_hall matches 1 if score #party dw.o_throw_the_levers matches 1 unless score #party dw.o_enter_the_vault matches 1 if entity @s[x=516,dx=2,y=64,dy=2,z=183,dz=2] run function gallery:complete_o_enter_the_vault
execute as @a if score #party dw.qa_long_hall matches 1 if score #party dw.o_enter_the_vault matches 1 unless score #party dw.o_enter_the_cistern matches 1 if entity @s[x=516,dx=2,y=66,dy=2,z=195,dz=2] run function gallery:complete_o_enter_the_cistern
execute as @a if score #party dw.qa_long_hall matches 1 if score #party dw.o_enter_the_cistern matches 1 unless score #party dw.o_climb_to_the_ledge matches 1 if entity @s[x=516,dx=2,y=66,dy=2,z=203,dz=2] run function gallery:complete_o_climb_to_the_ledge
execute as @a if score #party dw.qa_long_hall matches 1 if score #party dw.o_climb_to_the_ledge matches 1 unless score #party dw.o_walk_the_culvert matches 1 if entity @s[x=512,dx=2,y=65,dy=2,z=192,dz=2] run function gallery:complete_o_walk_the_culvert
execute as @a if score #party dw.qa_far_hall matches 1 unless score #party dw.mode matches 1 if score #party dw.o_answer_the_marshal matches 1 unless score #party dw.f_hall_sealed matches 1 if score #party dw.s_labels_read matches ..9 if score #party dw.s_labels_read matches ..9 unless score #party dw.o_clear_the_muster matches 1 if score #muster dw.wave matches ..0 run function gallery:complete_o_clear_the_muster
scoreboard players set #hold dw.sys 0
execute as @a if score #party dw.qa_far_hall matches 1 unless score #party dw.mode matches 1 if score #party dw.o_clear_the_muster matches 1 if score #party dw.f_muster_cleared matches 1 unless score #party dw.f_hall_sealed matches 1 if score #party dw.s_labels_read matches ..9 unless score #party dw.o_take_the_bone matches 1 store result score @s dw.hold if items entity @s container.* minecraft:bone
execute as @a if score #party dw.qa_far_hall matches 1 unless score #party dw.mode matches 1 if score #party dw.o_clear_the_muster matches 1 if score #party dw.f_muster_cleared matches 1 unless score #party dw.f_hall_sealed matches 1 if score #party dw.s_labels_read matches ..9 unless score #party dw.o_take_the_bone matches 1 run scoreboard players operation #hold dw.sys += @s dw.hold
execute as @a if score #party dw.qa_far_hall matches 1 unless score #party dw.mode matches 1 if score #party dw.o_clear_the_muster matches 1 if score #party dw.f_muster_cleared matches 1 unless score #party dw.f_hall_sealed matches 1 if score #party dw.s_labels_read matches ..9 unless score #party dw.o_take_the_bone matches 1 if score @s dw.hold matches 1.. if score #hold dw.sys matches 1.. run function gallery:complete_o_take_the_bone
execute as @a if score #party dw.qa_far_hall matches 1 unless score #party dw.mode matches 1 if score #party dw.o_walk_the_long_gallery matches 1 if score #party dw.f_muster_cleared matches 1 if score #party dw.f_treads_held matches 1 unless score #party dw.f_hall_sealed matches 1 unless score #party dw.o_climb_the_loft matches 1 unless score #party dw.x_climb_the_loft matches 1 unless score #party dw.of_climb_the_loft matches 1 if entity @s[x=18,dx=2,y=69,dy=2,z=17,dz=2] run function gallery:complete_o_climb_the_loft
execute as @a if score #party dw.qa_far_hall matches 1 unless score #party dw.mode matches 1 if score #party dw.o_climb_onto_the_cabin matches 1 if score #party dw.f_muster_cleared matches 1 if score #party dw.s_labels_read matches 1.. unless score #party dw.o_reach_the_end matches 1 if entity @s[x=10,dx=2,y=66,dy=2,z=24,dz=2] run function gallery:complete_o_reach_the_end
execute as @a if score #party dw.qa_far_hall matches 1 unless score #party dw.mode matches 1 if score #party dw.os_climb_the_loft matches 1 if score #party dw.f_muster_cleared matches 1 unless score #party dw.o_board_the_ferry matches 1 if entity @s[x=8,dx=2,y=68,dy=2,z=20,dz=2] run function gallery:complete_o_board_the_ferry
execute as @a if score #party dw.qa_far_hall matches 1 unless score #party dw.mode matches 1 if score #party dw.o_board_the_ferry matches 1 if score #party dw.f_muster_cleared matches 1 unless score #party dw.o_cross_the_strait matches 1 if entity @s[x=1,dx=2,y=66,dy=2,z=27,dz=2] run function gallery:complete_o_cross_the_strait
execute as @a if score #party dw.qa_far_hall matches 1 unless score #party dw.mode matches 1 if score #party dw.o_cross_the_strait matches 1 if score #party dw.f_muster_cleared matches 1 unless score #party dw.o_climb_onto_the_cabin matches 1 if entity @s[x=3,dx=2,y=70,dy=2,z=25,dz=2] run function gallery:complete_o_climb_onto_the_cabin
execute as @a if score #party dw.qa_far_hall matches 1 unless score #party dw.mode matches 1 if score #party dw.o_take_the_bone matches 1 if score #party dw.f_muster_cleared matches 1 unless score #party dw.f_hall_sealed matches 1 unless score #party dw.o_walk_the_long_gallery matches 1 if entity @s[x=27,dx=2,y=73,dy=2,z=5,dz=2] run function gallery:complete_o_walk_the_long_gallery
execute as @a if score #party dw.qa_far_hall matches 1 unless score #party dw.mode matches 1 unless score #party dw.o_back_in_the_hall matches 1 if entity @s[x=13,dx=4,y=65,dy=4,z=0,dz=4] run function gallery:complete_o_back_in_the_hall
execute as @a if score #party dw.qa_far_hall matches 1 unless score #party dw.mode matches 1 if score #party dw.o_clear_the_muster matches 1 if score #party dw.f_hall_open matches 1 unless score #party dw.f_hall_sealed matches 1 if score #party dw.s_labels_read matches ..9 if score #party dw.s_labels_read matches ..9 unless score #party dw.o_hear_the_hall_fall_quiet matches 1 if score #party dw.f_muster_cleared matches 1 run function gallery:complete_o_hear_the_hall_fall_quiet
execute as @e[type=#gallery:frames,tag=dw_holder] unless items entity @s contents * run data merge entity @s {Fixed:1b,Invulnerable:1b}
execute unless score #trig_skip_the_label dw.sys matches 1 unless score #party dw.f_hall_sealed matches 1 if entity @e[tag=dw_trig_skip_the_label,nbt={attack:{}}] run function gallery:trig_skip_the_label
execute unless score #trig_reach_the_vantage dw.sys matches 1 unless score #party dw.f_hall_sealed matches 1 positioned 15 67 27 if entity @a[distance=..5,tag=!dw_cutscene] if score #party dw.f_read_the_label matches 1 run function gallery:trig_reach_the_vantage
execute unless score #trig_stand_in_the_second_bay dw.sys matches 1 positioned 259 67 10 if entity @a[distance=..3,tag=!dw_cutscene] run function gallery:trig_stand_in_the_second_bay
execute unless score #party dw.f_sentinel_sunk matches 1 if entity @e[tag=dw_asm_sentinel_hit,nbt={attack:{}}] run function gallery:trig_strike_the_sentinel
execute unless score #trig_glimpse_the_marshal dw.sys matches 1 positioned 15 67 19 if entity @a[distance=..6,tag=!dw_cutscene] run function gallery:trig_glimpse_the_marshal
execute as @a[x=15,dx=0,y=67,dy=0,z=24,dz=0,tag=!dw_cutscene,tag=!dw_stp_step_on_the_plate] run function gallery:step_step_on_the_plate
execute as @a[tag=dw_stp_step_on_the_plate] unless entity @s[x=15,dx=0,y=67,dy=0,z=24,dz=0] run tag @s remove dw_stp_step_on_the_plate
execute unless score #trig_test_the_treads dw.sys matches 1 positioned 19 70 20 if entity @a[distance=..2,tag=!dw_cutscene] if score #party dw.f_flight_relaid matches 1 run function gallery:trig_test_the_treads
scoreboard players set #whn_the_muster_forms dw.sys 0
execute if score #party dw.s_muster_mustered matches 1.. run scoreboard players set #whn_the_muster_forms dw.sys 1
execute if score #whn_the_muster_forms dw.sys matches 0 run scoreboard players set #wh_the_muster_forms dw.sys 0
execute unless score #trig_the_muster_forms dw.sys matches 1 unless score #wh_the_muster_forms dw.sys matches 1 if score #whn_the_muster_forms dw.sys matches 1 run function gallery:when_the_muster_forms
scoreboard players set #whn_the_gull_casts_off dw.sys 0
execute if score #party dw.s_aboard_the_gull matches 1.. run scoreboard players set #whn_the_gull_casts_off dw.sys 1
execute if score #whn_the_gull_casts_off dw.sys matches 0 run scoreboard players set #wh_the_gull_casts_off dw.sys 0
execute unless score #trig_the_gull_casts_off dw.sys matches 1 unless score #wh_the_gull_casts_off dw.sys matches 1 if score #whn_the_gull_casts_off dw.sys matches 1 run function gallery:when_the_gull_casts_off
execute if entity @e[tag=dw_trig_warm_at_the_hearth,nbt={interaction:{}}] run function gallery:trig_warm_at_the_hearth
scoreboard players set #whn_the_hall_stands_open dw.sys 0
execute if score #party dw.f_hall_open matches 1 run scoreboard players set #whn_the_hall_stands_open dw.sys 1
execute if score #whn_the_hall_stands_open dw.sys matches 0 run scoreboard players set #wh_the_hall_stands_open dw.sys 0
execute unless score #trig_the_hall_stands_open dw.sys matches 1 unless score #wh_the_hall_stands_open dw.sys matches 1 if score #whn_the_hall_stands_open dw.sys matches 1 run function gallery:when_the_hall_stands_open
scoreboard players set #whn_the_count_reaches_three dw.sys 0
execute if score #party dw.c_count_kept matches 1 run scoreboard players set #whn_the_count_reaches_three dw.sys 1
execute if score #whn_the_count_reaches_three dw.sys matches 0 run scoreboard players set #wh_the_count_reaches_three dw.sys 0
execute unless score #trig_the_count_reaches_three dw.sys matches 1 unless score #wh_the_count_reaches_three dw.sys matches 1 if score #whn_the_count_reaches_three dw.sys matches 1 run function gallery:when_the_count_reaches_three
execute unless score #trig_west_bay dw.sys matches 1 positioned 21 67 27 if entity @a[distance=..4,tag=!dw_cutscene] run function gallery:trig_west_bay
execute as @e[tag=dw_trig_skip_the_label] run data remove entity @s attack
execute as @e[tag=dw_asm_sentinel_hit] run data remove entity @s attack
execute as @e[tag=dw_trig_warm_at_the_hearth] run data remove entity @s interaction
function gallery:pst_trig_ferry_tiller
execute if score #pst_trig_ferry_tiller dw.sys matches 1 run kill @e[tag=dw_trig_ferry_tiller]
execute unless score #pst_trig_ferry_tiller dw.sys matches 1 unless entity @e[tag=dw_trig_ferry_tiller] run summon minecraft:interaction 13.5 68.99 21.5 {width:0.52f,height:0.395f,response:1b,Invulnerable:1b,Tags:["dw_fixture","dw_trig_ferry_tiller","dw_trig_dw_answer_trig_ferry_tiller_not_yet"]}
function gallery:pst_trig_cabin_tiller
execute if score #pst_trig_cabin_tiller dw.sys matches 1 run kill @e[tag=dw_trig_cabin_tiller]
execute unless score #pst_trig_cabin_tiller dw.sys matches 1 unless entity @e[tag=dw_trig_cabin_tiller] run summon minecraft:interaction 2.5 67.99 29.5 {width:0.52f,height:0.395f,response:1b,Invulnerable:1b,Tags:["dw_fixture","dw_trig_cabin_tiller","dw_trig_dw_answer_trig_cabin_tiller_not_yet"]}
function gallery:pst_trig_pull_the_sluice
execute if score #pst_trig_pull_the_sluice dw.sys matches 1 run kill @e[tag=dw_trig_pull_the_sluice]
execute unless score #pst_trig_pull_the_sluice dw.sys matches 1 unless entity @e[tag=dw_trig_pull_the_sluice] run summon minecraft:interaction 17.5 66.99 1.5 {width:0.52f,height:0.395f,response:1b,Invulnerable:1b,Tags:["dw_fixture","dw_trig_pull_the_sluice","dw_trig_dw_answer_trig_pull_the_sluice_not_yet","dw_trig_dw_answer_trig_pull_the_sluice_done"]}
tag @a[tag=dw_acted_obj_press_the_case] remove dw_acted_obj_press_the_case
tag @a[tag=dw_acted_obj_lay_an_emerald] remove dw_acted_obj_lay_an_emerald
tag @a[tag=dw_acted_obj_open_the_bay_door] remove dw_acted_obj_open_the_bay_door
tag @a[tag=dw_acted_obj_lift_the_lid] remove dw_acted_obj_lift_the_lid
tag @a[tag=dw_acted_obj_lay_the_toll] remove dw_acted_obj_lay_the_toll
tag @a[tag=dw_acted_obj_row_the_basin] remove dw_acted_obj_row_the_basin
tag @a[tag=dw_acted_trig_read_the_label] remove dw_acted_trig_read_the_label
tag @a[tag=dw_acted_trig_strike_the_hearth] remove dw_acted_trig_strike_the_hearth
tag @a[tag=dw_acted_trig_ferry_tiller] remove dw_acted_trig_ferry_tiller
tag @a[tag=dw_acted_trig_cabin_tiller] remove dw_acted_trig_cabin_tiller
tag @a[tag=dw_acted_trig_pull_the_sluice] remove dw_acted_trig_pull_the_sluice
tag @a[tag=dw_acted_trig_knock_the_bay] remove dw_acted_trig_knock_the_bay
tag @a[tag=dw_acted_sc_side_door] remove dw_acted_sc_side_door
tag @a[tag=dw_acted_bf_0] remove dw_acted_bf_0
tag @a[tag=dw_acted_tgdis_inner_door] remove dw_acted_tgdis_inner_door
tag @a[tag=dw_acted_trig_skip_the_label] remove dw_acted_trig_skip_the_label
tag @a[tag=dw_acted_trig_strike_the_sentinel] remove dw_acted_trig_strike_the_sentinel
tag @a[tag=dw_acted_trig_ask_the_page] remove dw_acted_trig_ask_the_page
execute unless score #trapfire_plate dw.sys matches 1 unless score #trapdis_plate dw.sys matches 1 if entity @a[x=15,dx=0,y=67,dy=0,z=24,dz=0,tag=!dw_cutscene] run function gallery:trap_fire_plate
execute unless entity @a[x=15,dx=0,y=67,dy=0,z=24,dz=0,tag=!dw_cutscene] run scoreboard players set #trapfire_plate dw.sys 0
execute unless score #trapfire_wire dw.sys matches 1 if score #trapgate_wire dw.sys matches 1 if entity @a[x=5,dx=0,y=67,dy=0,z=22,dz=0,tag=!dw_cutscene] run function gallery:trap_fire_wire
scoreboard players set #trapfire_chest dw.sys 0
function gallery:trap_gate_tick
execute as @a[scores={dw.rest=1,dw.rest_at=0}] run function gallery:bonfire_pick_save_0
execute as @a[scores={dw.rest=2,dw.rest_at=0}] run function gallery:bonfire_pick_rest_0
scoreboard players set #alive dw.sys 0
execute as @a unless data entity @s {Health:0.0f} unless score @s dw.rwait matches 1.. run scoreboard players add #alive dw.sys 1
execute store result score #present dw.sys if entity @a
execute if score #alive dw.sys matches 0 if entity @a run scoreboard players set #wipe dw.sys 1
execute if score #alive dw.sys matches 0 run tag @a add dw_wiped
execute if score #alive dw.sys matches 0 as @a if score @s dw.rwait matches 1.. run function gallery:rw_release
execute as @a if score @s dw.rwait matches 1.. run function gallery:rw_lock
execute unless score #cs_live dw.sys matches 1.. as @a if score @s dw.rwait matches 1.. run function gallery:rw_tick
execute as @a run function gallery:cp_respawn_check
function gallery:lethal_west_pit
function gallery:lethal_lid_pit_tick
function gallery:loop_long_gallery_poll
function gallery:loop_the_hall_that_runs_on_poll
execute if score #party dw.f_lid_fell matches 1 unless score #party dw.f_boarded matches 1 if score #party dw.f_lid_fell matches 1 unless score #pulse_the_heart dw.sys matches 1 run function gallery:pulse_the_heart
execute if score #party dw.f_boarded matches 1 unless score #pulse_the_heart_racing dw.sys matches 1 run function gallery:pulse_the_heart_racing
execute if score #stealth dw.sys matches 1 run function gallery:stealth_tick_1
function gallery:hb_wave_muster
function gallery:hb_wave_lane
function gallery:hb_wave_edge
function gallery:hb_actor_hall_moth
execute if score #asm_sentinel_live dw.sys matches 1 run function gallery:asm_tick_sentinel
execute if score #asm_arm_live dw.sys matches 1 run function gallery:asm_tick_arm
function gallery:watch_tick
function gallery:hop_tick
execute if score #ron_the_march dw.sys matches 1 as @a run function gallery:race_the_march_body
execute if score #ron_the_march dw.sys matches 1 as @e[tag=dw_actor_standard_bearer,type=!minecraft:interaction] run function gallery:race_the_march_body
execute if score #ron_up_the_lane dw.sys matches 1 as @a run function gallery:race_up_the_lane_body
execute if score #ron_round_the_paddock dw.sys matches 1 as @a run function gallery:race_round_the_paddock_body
execute if score #ron_down_the_basin dw.sys matches 1 as @a run function gallery:race_down_the_basin_body
execute if score #ron_down_the_yard dw.sys matches 1 as @a run function gallery:race_down_the_yard_body
execute if score #ron_along_the_line dw.sys matches 1 as @a run function gallery:race_along_the_line_body
scoreboard players add @a[scores={dw.classed=1}] dw.gr 0
execute as @a[scores={dw.classed=1}] unless score @s dw.gr = #all dw.gr run function gallery:grant_owed
scoreboard players add @a[scores={dw.classed=1}] dw.xc 0
execute as @a[scores={dw.classed=1}] unless data entity @s {Health:0.0f} unless score @s dw.rwait matches 1.. if entity @s[tag=!dw_cutscene] if score #party dw.xc matches 1.. unless score @s dw.xc = #party dw.xc run function gallery:cross_owed
execute as @a[scores={dw.classed=1}] unless data entity @s {Health:0.0f} unless score @s dw.rwait matches 1.. if entity @s[tag=!dw_cutscene] if score #party dw.xc matches 1.. if score @s dw.xd matches 1.. run function gallery:cross_owed
execute unless score #party dw.s_labels_read = #party dw.sh_labels_read run function gallery:st_show_labels_read
execute as @a unless score @s dw.s_tokens = @s dw.sh_tokens run function gallery:st_show_tokens
execute as @a unless score @s dw.s_relics = @s dw.sh_relics run function gallery:st_show_relics
execute as @a unless score @s dw.s_toll = @s dw.sh_toll run function gallery:st_show_toll
execute as @a unless score @s dw.s_keepsake = @s dw.sh_keepsake run function gallery:st_show_keepsake
execute unless score #party dw.s_bounty = #party dw.sh_bounty run function gallery:st_show_bounty
execute as @a[scores={dw.shop=1,dw.shop_at=0}] run function gallery:shop_pick_0_0
execute as @a[scores={dw.shop=2,dw.shop_at=0}] run function gallery:shop_pick_0_1
execute as @a[scores={dw.shop=3,dw.shop_at=0}] run function gallery:shop_pick_0_2
execute as @e[tag=dw_stk] at @s run function gallery:stk_gc
execute as @a[tag=!dw_guide_seeded] run function gallery:guide_seed
function gallery:guide_scan
function gallery:hl_poll_o_hear_the_curator
function gallery:hl_poll_o_press_the_case
function gallery:hl_poll_o_take_the_emeralds
function gallery:hl_poll_o_take_the_seal
function gallery:hl_poll_o_take_the_second_seal
function gallery:hl_poll_o_clear_the_muster
function gallery:hl_poll_t_ferry_tiller
function gallery:hl_poll_t_valve_first
function gallery:hl_poll_p_sc_side_door
function gallery:hl_poll_p_bf_0
function gallery:hl_poll_p_shop_0
function gallery:hl_poll_p_trapdis_plate
function gallery:hl_poll_p_tgdis_inner_door
function gallery:hl_poll_stake
function gallery:guide_strays
execute as @e[type=minecraft:player,scores={dw.gdeath=1..}] run function gallery:guide_respawn
execute as @a[scores={dw.classed=1}] unless score @s dw.gseen = #epoch dw.guide run function gallery:guide_refresh
execute as @a[scores={dw.cpick=1..}] run function gallery:compass_pick
scoreboard players remove @a[scores={dw.cuse=1..}] dw.cuse 1
execute if score #gclock dw.guide matches 0 as @a[scores={dw.tbody=1}] run function gallery:compass_aim_followed
execute as @a[tag=dw_caim_next] run function gallery:compass_aim_followed
tag @a remove dw_caim_next
