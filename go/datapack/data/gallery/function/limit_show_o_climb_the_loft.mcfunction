bossbar set gallery:limit_climb_the_loft players @a
scoreboard players set #c60 dw.sys 60
scoreboard players set #c10 dw.sys 10
scoreboard players operation #ltm_climb_the_loft dw.sys = #lt_climb_the_loft dw.sys
scoreboard players operation #ltm_climb_the_loft dw.sys /= #c60 dw.sys
scoreboard players operation #ltt_climb_the_loft dw.sys = #lt_climb_the_loft dw.sys
scoreboard players operation #ltt_climb_the_loft dw.sys %= #c60 dw.sys
scoreboard players operation #ltu_climb_the_loft dw.sys = #ltt_climb_the_loft dw.sys
scoreboard players operation #ltu_climb_the_loft dw.sys %= #c10 dw.sys
scoreboard players operation #ltt_climb_the_loft dw.sys /= #c10 dw.sys
execute store result bossbar gallery:limit_climb_the_loft value run scoreboard players get #lt_climb_the_loft dw.sys
bossbar set gallery:limit_climb_the_loft name {"color":"yellow","fallback":"%s — %s","translate":"delve.gallery.delvewright.ui.limit.countdown","with":[{"fallback":"Climb to the mezzanine","translate":"delve.gallery.obj.far-hall.climb-the-loft.title"},[{"score":{"name":"#ltm_climb_the_loft","objective":"dw.sys"}},{"text":":"},{"score":{"name":"#ltt_climb_the_loft","objective":"dw.sys"}},{"score":{"name":"#ltu_climb_the_loft","objective":"dw.sys"}}]]}
