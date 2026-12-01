scoreboard players set #mh_climb_the_loft dw.sys 0
execute if score #party dw.os_climb_the_loft matches 1 run return 0
execute if score #lt_climb_the_loft dw.sys matches ..0 run scoreboard players set #lt_climb_the_loft dw.sys 1
bossbar set gallery:limit_climb_the_loft visible true
schedule function gallery:limit_tick_o_climb_the_loft 20t replace
execute store result storage dw:mode t int 20 run scoreboard players get #lt_climb_the_loft dw.sys
function gallery:mode_resched_o_climb_the_loft with storage dw:mode
