scoreboard players set #lane dw.wave 2
scoreboard players set #wcred_lane dw.sys 0
summon minecraft:vindicator 5.5 67.0 28.5 {Tags:["dw_wave_lane","dw_lead_lane"],PersistenceRequired:1b,equipment:{mainhand:{id:"minecraft:iron_axe",count:1}},drop_chances:{mainhand:0.0f},DeathLootTable:"gallery:dw_drop/wave_lane_0",attributes:[{id:"minecraft:follow_range",base:8.0}],Patrolling:1b,PatrolLeader:1b,patrol_target:[I;25,67,29]}
summon minecraft:vindicator 5.5 67.0 27.5 {Tags:["dw_wave_lane"],PersistenceRequired:1b,equipment:{mainhand:{id:"minecraft:iron_axe",count:1}},drop_chances:{mainhand:0.0f},DeathLootTable:"gallery:dw_drop/wave_lane_0",attributes:[{id:"minecraft:follow_range",base:8.0}],Patrolling:1b,patrol_target:[I;25,67,29]}
scoreboard players set #lane_lane dw.sys 0
schedule function gallery:lane_tick_lane 30t
function gallery:hb_max_wave_lane
