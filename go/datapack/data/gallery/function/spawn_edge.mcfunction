scoreboard players set #edge dw.wave 1
scoreboard players set #wcred_edge dw.sys 0
summon minecraft:skeleton 14.5 67.0 29.5 {Tags:["dw_wave_edge"],PersistenceRequired:1b,CustomName:{fallback:"The Edge Sentry",translate:"delve.gallery.wave.edge.mob.0.name"},CustomNameVisible:1b,equipment:{mainhand:{id:"minecraft:bow",count:1}},drop_chances:{mainhand:0.0f},attributes:[{id:"minecraft:follow_range",base:12.0}]}
function gallery:hb_max_wave_edge
