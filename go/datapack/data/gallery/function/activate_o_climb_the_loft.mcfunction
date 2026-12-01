scoreboard players set #act_climb_the_loft dw.sys 1
scoreboard players set #lt_climb_the_loft dw.sys 35
bossbar add gallery:limit_climb_the_loft ""
bossbar set gallery:limit_climb_the_loft max 35
bossbar set gallery:limit_climb_the_loft color yellow
function gallery:limit_show_o_climb_the_loft
schedule function gallery:limit_tick_o_climb_the_loft 20t replace
schedule function gallery:expire_o_climb_the_loft 700t replace
