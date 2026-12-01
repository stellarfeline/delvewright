# Environment sealing (spec-0002): box garden — nothing left to vanilla chance.
gamerule spawn_mobs false
gamerule advance_time false
gamerule advance_weather false
gamerule fire_spread_radius_around_player 0
gamerule mob_griefing false
gamerule entity_drops true
gamerule respawn_radius 0
gamerule keep_inventory true
gamerule send_command_feedback false
time set 108959
gamerule tnt_explodes false
weather clear
difficulty normal
scoreboard objectives add dw.class trigger
scoreboard objectives add dw.classed dummy
scoreboard objectives add dw.dlg_shown dummy
scoreboard objectives add dw.rest trigger
scoreboard objectives add dw.rest_at dummy
scoreboard objectives add dw.dlg_curator trigger
scoreboard objectives add dw.dlg_warden trigger
scoreboard objectives add dw.dlg_factor trigger
scoreboard objectives add dw.dlg_marshal trigger
scoreboard objectives add dw.dlg_copyist trigger
scoreboard objectives add dw.dlg_groom trigger
scoreboard objectives add dw.o_hear_the_curator dummy
scoreboard objectives add dw.o_press_the_case dummy
scoreboard objectives add dw.o_take_the_emeralds dummy
scoreboard objectives add dw.o_reach_the_counter dummy
scoreboard objectives add dw.o_lay_an_emerald dummy
scoreboard objectives add dw.o_take_the_seal dummy
scoreboard objectives add dw.o_take_the_second_seal dummy
scoreboard objectives add dw.o_raise_the_seal dummy
scoreboard objectives add dw.o_answer_the_marshal dummy
scoreboard objectives add dw.o_clear_the_muster dummy
scoreboard objectives add dw.o_take_the_bone dummy
scoreboard objectives add dw.o_climb_the_loft dummy
scoreboard objectives add dw.o_reach_the_end dummy
scoreboard objectives add dw.o_board_the_ferry dummy
scoreboard objectives add dw.o_cross_the_strait dummy
scoreboard objectives add dw.o_climb_onto_the_cabin dummy
scoreboard objectives add dw.o_walk_the_long_gallery dummy
scoreboard objectives add dw.o_back_in_the_hall dummy
scoreboard objectives add dw.o_hear_the_hall_fall_quiet dummy
scoreboard objectives add dw.o_look_in_the_east_bay dummy
scoreboard objectives add dw.o_look_in_the_west_bay dummy
scoreboard objectives add dw.o_look_into_the_well dummy
scoreboard objectives add dw.o_open_the_bay_door dummy
scoreboard objectives add dw.o_stand_at_the_arrival dummy
scoreboard objectives add dw.o_stand_at_the_vantage dummy
scoreboard objectives add dw.o_lift_the_lid dummy
scoreboard objectives add dw.o_scoop_the_axolotl dummy
scoreboard objectives add dw.o_arrive_at_the_porch dummy
scoreboard objectives add dw.o_reach_the_hall_end dummy
scoreboard objectives add dw.o_catch_the_hen dummy
scoreboard objectives add dw.o_ride_clover dummy
scoreboard objectives add dw.o_fish_off_the_slip dummy
scoreboard objectives add dw.o_lay_the_toll dummy
scoreboard objectives add dw.o_row_the_basin dummy
scoreboard objectives add dw.o_open_the_crate dummy
scoreboard objectives add dw.o_ask_the_groom dummy
scoreboard objectives add dw.o_ride_the_line dummy
scoreboard objectives add dw.o_land_the_spark dummy
scoreboard objectives add dw.o_enter_the_works dummy
scoreboard objectives add dw.o_hit_the_target dummy
scoreboard objectives add dw.o_stand_on_the_plate dummy
scoreboard objectives add dw.o_throw_the_levers dummy
scoreboard objectives add dw.o_enter_the_vault dummy
scoreboard objectives add dw.o_enter_the_cistern dummy
scoreboard objectives add dw.o_climb_to_the_ledge dummy
scoreboard objectives add dw.o_walk_the_culvert dummy
scoreboard objectives add dw.qa_near_hall dummy
scoreboard objectives add dw.q_near_hall dummy
scoreboard objectives add dw.qa_far_hall dummy
scoreboard objectives add dw.q_far_hall dummy
scoreboard objectives add dw.qa_the_reliquary dummy
scoreboard objectives add dw.q_the_reliquary dummy
scoreboard objectives add dw.qa_long_hall dummy
scoreboard objectives add dw.q_long_hall dummy
scoreboard objectives add dw.campaign dummy
scoreboard objectives add dw.wave dummy
scoreboard players set #wcred_muster dw.sys 0
scoreboard players set #kf_w_muster dw.sys 0
scoreboard players set #wcred_lane dw.sys 0
scoreboard players set #kf_w_lane dw.sys 0
scoreboard players set #wcred_edge dw.sys 0
scoreboard players set #kf_w_edge dw.sys 0
scoreboard players set #wcred_yard_hen dw.sys 0
scoreboard players set #wcred_loft_bat dw.sys 0
scoreboard players set #kf_w_loft_bat dw.sys 0
scoreboard players set #kf_a_hall_moth dw.sys 0
scoreboard objectives add dw.f_boarded dummy
scoreboard objectives add dw.f_count_reached dummy
scoreboard objectives add dw.f_flight_relaid dummy
scoreboard objectives add dw.f_gate_jammed dummy
scoreboard objectives add dw.f_hall_open dummy
scoreboard objectives add dw.f_hall_sealed dummy
scoreboard objectives add dw.f_lid_fell dummy
scoreboard objectives add dw.f_loft_went_dark dummy
scoreboard objectives add dw.f_mark_struck dummy
scoreboard objectives add dw.f_muster_cleared dummy
scoreboard objectives add dw.f_plate_disarmed dummy
scoreboard objectives add dw.f_read_the_label dummy
scoreboard objectives add dw.f_saw_the_reliquary dummy
scoreboard objectives add dw.f_sentinel_sunk dummy
scoreboard objectives add dw.f_skipped_the_label dummy
scoreboard objectives add dw.f_treads_held dummy
scoreboard objectives add dw.f_valves_turned dummy
scoreboard objectives add dw.s_labels_read dummy
scoreboard objectives add dw.s_tokens dummy
scoreboard objectives add dw.s_relics dummy
scoreboard objectives add dw.s_toll dummy
scoreboard objectives add dw.s_keepsake dummy
scoreboard objectives add dw.s_bounty dummy
scoreboard objectives add dw.s_sentinel_hits dummy
scoreboard objectives add dw.s_gallery_crossings dummy
scoreboard objectives add dw.s_long_hall_crossings dummy
scoreboard objectives add dw.s_valve_round dummy
scoreboard objectives add dw.s_hearth_struck dummy
scoreboard objectives add dw.s_bay_knocks dummy
scoreboard objectives add dw.s_muster_mustered dummy
scoreboard objectives add dw.s_usher_at_the_door dummy
scoreboard objectives add dw.s_copyist_at_the_desk dummy
scoreboard objectives add dw.s_villagers_about dummy
scoreboard objectives add dw.s_aboard_the_gull dummy
scoreboard objectives add dw.c_muster_mustered dummy
scoreboard objectives add dw.c_aboard_the_gull dummy
scoreboard objectives add dw.c_hall_unsealed dummy
scoreboard objectives add dw.c_labels_unread dummy
scoreboard objectives add dw.c_lid_fell dummy
scoreboard objectives add dw.c_hall_opened dummy
scoreboard objectives add dw.c_muster_cleared dummy
scoreboard objectives add dw.c_seal_raised_in_the_hall dummy
scoreboard objectives add dw.c_count_kept dummy
scoreboard objectives add dw.c_spark_landed dummy
scoreboard objectives add dw.c_works_plate_pressed dummy
scoreboard objectives add dw.c_works_levers dummy
scoreboard objectives add dw.c_works_target_hit dummy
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
scoreboard objectives modify dw.s_bounty displayname {"fallback":"Bounty","translate":"delve.gallery.state.bounty.name"}
scoreboard objectives modify dw.s_bounty numberformat styled {"color":"gold"}
scoreboard objectives setdisplay sidebar dw.s_bounty
scoreboard players operation dw.party dw.s_bounty = #party dw.s_bounty
scoreboard players display name dw.party dw.s_bounty {"fallback":"Bounty","translate":"delve.gallery.state.bounty.name"}
scoreboard objectives add dw.bd.hall_race dummy {"fallback":"The Long Hall Race","translate":"delve.gallery.board.hall-race.title"}
scoreboard objectives add dw.rc.the_march dummy
scoreboard objectives add dw.rn.the_march dummy
scoreboard players set #ron_the_march dw.sys 0
scoreboard players set #rfin_the_march dw.sys 0
scoreboard players set #r1st_the_march dw.sys 0
scoreboard objectives add dw.rc.up_the_lane dummy
scoreboard objectives add dw.rn.up_the_lane dummy
scoreboard players set #ron_up_the_lane dw.sys 0
scoreboard players set #rfin_up_the_lane dw.sys 0
scoreboard players set #r1st_up_the_lane dw.sys 0
scoreboard objectives add dw.rc.round_the_paddock dummy
scoreboard objectives add dw.rn.round_the_paddock dummy
scoreboard players set #ron_round_the_paddock dw.sys 0
scoreboard players set #rfin_round_the_paddock dw.sys 0
scoreboard players set #r1st_round_the_paddock dw.sys 0
scoreboard objectives add dw.rc.down_the_basin dummy
scoreboard objectives add dw.rn.down_the_basin dummy
scoreboard players set #ron_down_the_basin dw.sys 0
scoreboard players set #rfin_down_the_basin dw.sys 0
scoreboard players set #r1st_down_the_basin dw.sys 0
scoreboard objectives add dw.rc.down_the_yard dummy
scoreboard objectives add dw.rn.down_the_yard dummy
scoreboard players set #ron_down_the_yard dw.sys 0
scoreboard players set #rfin_down_the_yard dw.sys 0
scoreboard players set #r1st_down_the_yard dw.sys 0
scoreboard objectives add dw.rc.along_the_line dummy
scoreboard objectives add dw.rn.along_the_line dummy
scoreboard players set #ron_along_the_line dw.sys 0
scoreboard players set #rfin_along_the_line dw.sys 0
scoreboard players set #r1st_along_the_line dw.sys 0
scoreboard objectives add dw.mode dummy
scoreboard players add #party dw.mode 0
scoreboard objectives add dw.sh_labels_read dummy
scoreboard players set #party dw.sh_labels_read 0
scoreboard objectives add dw.sh_tokens dummy
scoreboard objectives add dw.sh_relics dummy
scoreboard objectives add dw.sh_toll dummy
scoreboard objectives add dw.sh_keepsake dummy
scoreboard objectives add dw.sh_bounty dummy
scoreboard players set #party dw.sh_bounty 0
scoreboard objectives add dw.shop trigger
scoreboard objectives add dw.shop_at dummy
scoreboard players set #cp dw.sys -1
scoreboard players set #stk_100 dw.sys 100
scoreboard objectives add dw.kv0_tokens dummy
scoreboard objectives add dw.kl0_tokens dummy
scoreboard objectives add dw.kx0_tokens dummy
scoreboard objectives add dw.ky0_tokens dummy
scoreboard objectives add dw.kz0_tokens dummy
scoreboard objectives add dw.kv1_tokens dummy
scoreboard objectives add dw.kl1_tokens dummy
scoreboard objectives add dw.kx1_tokens dummy
scoreboard objectives add dw.ky1_tokens dummy
scoreboard objectives add dw.kz1_tokens dummy
scoreboard players set #stk_p50 dw.sys 50
scoreboard objectives add dw.kv0_relics dummy
scoreboard objectives add dw.kl0_relics dummy
scoreboard objectives add dw.kx0_relics dummy
scoreboard objectives add dw.ky0_relics dummy
scoreboard objectives add dw.kz0_relics dummy
scoreboard objectives add dw.kv0_toll dummy
scoreboard objectives add dw.kl0_toll dummy
scoreboard objectives add dw.kx0_toll dummy
scoreboard objectives add dw.ky0_toll dummy
scoreboard objectives add dw.kz0_toll dummy
scoreboard objectives add dw.kv0_keepsake dummy
scoreboard objectives add dw.kl0_keepsake dummy
scoreboard objectives add dw.kx0_keepsake dummy
scoreboard objectives add dw.ky0_keepsake dummy
scoreboard objectives add dw.kz0_keepsake dummy
scoreboard objectives add dw.x_climb_the_loft dummy
scoreboard objectives add dw.os_climb_the_loft dummy
bossbar remove gallery:limit_climb_the_loft
scoreboard players set #lx_climb_the_loft dw.sys 0
scoreboard objectives add dw.os_stand_at_the_arrival dummy
scoreboard objectives add dw.os_stand_at_the_vantage dummy
scoreboard objectives add dw.of_climb_the_loft dummy
bossbar remove gallery:hb_wave_muster
bossbar add gallery:hb_wave_muster {"fallback":"The Muster","translate":"delve.gallery.wave.muster.health_bar.title"}
bossbar set gallery:hb_wave_muster style notched_6
bossbar set gallery:hb_wave_muster players
scoreboard players set #hbv_wave_muster dw.sys 0
scoreboard players set #hbm_wave_muster dw.sys 0
bossbar remove gallery:hb_wave_lane
bossbar add gallery:hb_wave_lane {"fallback":"The Lane Patrol","translate":"delve.gallery.wave.lane.health_bar.title"}
bossbar set gallery:hb_wave_lane players
scoreboard players set #hbv_wave_lane dw.sys 0
scoreboard players set #hbm_wave_lane dw.sys 0
bossbar remove gallery:hb_wave_edge
bossbar add gallery:hb_wave_edge {"fallback":"The Edge Sentry","translate":"delve.gallery.wave.edge.mob.0.name"}
bossbar set gallery:hb_wave_edge players
scoreboard players set #hbv_wave_edge dw.sys 0
scoreboard players set #hbm_wave_edge dw.sys 0
bossbar remove gallery:hb_actor_hall_moth
bossbar add gallery:hb_actor_hall_moth {"fallback":"The Hall Moth","translate":"delve.gallery.actor.hall-moth.name"}
bossbar set gallery:hb_actor_hall_moth color red
bossbar set gallery:hb_actor_hall_moth players
scoreboard players set #hbv_actor_hall_moth dw.sys 0
scoreboard players set #hbm_actor_hall_moth dw.sys 0
scoreboard objectives add dw.dmask dummy
scoreboard objectives add dw.cast dummy
scoreboard objectives add dw.i_press_the_case trigger
scoreboard objectives add dw.i_lay_an_emerald trigger
scoreboard objectives add dw.i_open_the_bay_door trigger
scoreboard objectives add dw.i_lift_the_lid trigger
scoreboard objectives add dw.i_lay_the_toll trigger
scoreboard objectives add dw.i_row_the_basin trigger
scoreboard objectives add dw.ann_hear_the_curator dummy
scoreboard objectives add dw.ann_press_the_case dummy
scoreboard objectives add dw.ann_take_the_emeralds dummy
scoreboard objectives add dw.ann_reach_the_counter dummy
scoreboard objectives add dw.ann_lay_an_emerald dummy
scoreboard objectives add dw.ann_take_the_seal dummy
scoreboard objectives add dw.ann_take_the_second_seal dummy
scoreboard objectives add dw.ann_raise_the_seal dummy
scoreboard objectives add dw.ann_answer_the_marshal dummy
scoreboard objectives add dw.ann_clear_the_muster dummy
scoreboard objectives add dw.ann_take_the_bone dummy
scoreboard objectives add dw.ann_climb_the_loft dummy
scoreboard objectives add dw.ann_board_the_ferry dummy
scoreboard objectives add dw.ann_cross_the_strait dummy
scoreboard objectives add dw.ann_climb_onto_the_cabin dummy
scoreboard objectives add dw.ann_walk_the_long_gallery dummy
scoreboard objectives add dw.ann_back_in_the_hall dummy
scoreboard objectives add dw.ann_hear_the_hall_fall_quiet dummy
scoreboard objectives add dw.ann_look_in_the_east_bay dummy
scoreboard objectives add dw.ann_look_in_the_west_bay dummy
scoreboard objectives add dw.ann_look_into_the_well dummy
scoreboard objectives add dw.ann_open_the_bay_door dummy
scoreboard objectives add dw.ann_stand_at_the_arrival dummy
scoreboard objectives add dw.ann_stand_at_the_vantage dummy
scoreboard objectives add dw.ann_lift_the_lid dummy
scoreboard objectives add dw.ann_scoop_the_axolotl dummy
scoreboard objectives add dw.ann_reach_the_hall_end dummy
scoreboard objectives add dw.ann_catch_the_hen dummy
scoreboard objectives add dw.ann_ride_clover dummy
scoreboard objectives add dw.ann_fish_off_the_slip dummy
scoreboard objectives add dw.ann_lay_the_toll dummy
scoreboard objectives add dw.ann_row_the_basin dummy
scoreboard objectives add dw.ann_open_the_crate dummy
scoreboard objectives add dw.ann_ask_the_groom dummy
scoreboard objectives add dw.ann_land_the_spark dummy
scoreboard objectives add dw.ann_enter_the_works dummy
scoreboard objectives add dw.ann_hit_the_target dummy
scoreboard objectives add dw.ann_stand_on_the_plate dummy
scoreboard objectives add dw.ann_throw_the_levers dummy
scoreboard objectives add dw.ann_enter_the_vault dummy
scoreboard objectives add dw.ann_enter_the_cistern dummy
scoreboard objectives add dw.ann_climb_to_the_ledge dummy
scoreboard objectives add dw.ann_walk_the_culvert dummy
scoreboard objectives add dw.hold dummy
scoreboard objectives add dw.gr dummy
scoreboard players add #all dw.gr 0
scoreboard objectives add dw.gr.0 dummy
scoreboard players add #all dw.gr.0 0
scoreboard objectives add dw.gr.1 dummy
scoreboard players add #all dw.gr.1 0
scoreboard objectives add dw.gr.2 dummy
scoreboard players add #all dw.gr.2 0
scoreboard objectives add dw.gr.3 dummy
scoreboard players add #all dw.gr.3 0
scoreboard players set #cp dw.sys -1
scoreboard objectives add dw.deaths deathCount
scoreboard objectives add dw.death_ack dummy
scoreboard players set #wipe dw.sys 0
scoreboard objectives add dw.rwait dummy
scoreboard objectives add dw.death_seen dummy
scoreboard players set #stealth dw.sys 0
scoreboard objectives add dw.st_grace dummy
scoreboard objectives add dw.st_safe dummy
scoreboard objectives add dw.cs_id dummy
scoreboard objectives add dw.cs_saved dummy
scoreboard objectives add dw.tpp dummy
scoreboard objectives add dw.xc dummy
scoreboard objectives add dw.xd deathCount
forceload add 0 0 30 30
forceload add 256 0 262 6
forceload add 256 7 262 13
forceload add 256 14 262 20
forceload add 512 0 522 206
forceload add -12 -12 43 43
forceload add 256 21 262 27
forceload add 256 21 262 27
forceload add 256 21 262 27
forceload add 256 7 262 13
forceload add 258 6 260 6
forceload add 258 6 260 6
forceload add 1 0 28 10
forceload add 1 1 29 29
forceload add 3 7 7 11
forceload add 22 19 28 25
forceload add 5 24 29 29
forceload add 23 1 29 6
forceload add 516 11 518 13
forceload add 1 4 1 11
forceload add 257 1 257 1
forceload add 514 186 514 186
forceload add 513 198 521 202
forceload add 514 166 514 166
forceload add 514 167 514 167
forceload add 514 175 514 175
forceload add 515 166 515 166
forceload add 515 167 515 167
forceload add 515 192 521 194
forceload add 517 164 517 164
forceload add 517 181 517 181
forceload add 518 166 519 167
forceload add 519 185 521 187
forceload add 519 185 521 187
forceload add 519 185 521 185
forceload add 519 186 519 186
forceload add 519 187 521 187
forceload add 519 185 521 187
forceload add 520 166 520 166
forceload add 520 166 520 166
forceload add 520 178 520 178
forceload add 521 186 521 186
scoreboard players set #placed dw.sys 0
scoreboard objectives add dw.guide dummy
scoreboard players set #epoch dw.guide 0
scoreboard players set #jr_press_the_case.1 dw.guide 0
scoreboard players set #jr_hear_the_curator.1 dw.guide 0
scoreboard players set #jr_climb_the_loft.1 dw.guide 0
scoreboard players set #jr_climb_the_loft.2 dw.guide 0
scoreboard players set #jr_take_the_emeralds.1 dw.guide 0
scoreboard players set #jr_climb_the_loft.3 dw.guide 0
scoreboard players set #jr_hear_the_curator.2 dw.guide 0
scoreboard players set #jr_hear_the_curator.3 dw.guide 0
scoreboard objectives add dw.gseen dummy
scoreboard objectives add dw.gdeath deathCount
scoreboard objectives add dw.track dummy
scoreboard objectives add dw.told dummy
scoreboard objectives add dw.cuse dummy
scoreboard objectives add dw.tnext dummy
scoreboard objectives add dw.tbody dummy
scoreboard objectives add dw.cpick trigger
team add dw_hl
team modify dw_hl color gold
scoreboard players set #init dw.sys 1
