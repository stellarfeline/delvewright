execute if score #party dw.mode matches 1 run return 0
function gallery:mode_off
scoreboard players set #party dw.mode 1
scoreboard players set #mh_climb_the_loft dw.sys 0
execute store result score #mh_climb_the_loft dw.sys run schedule clear gallery:expire_o_climb_the_loft
execute if score #mh_climb_the_loft dw.sys matches 1.. run schedule clear gallery:limit_tick_o_climb_the_loft
execute if score #mh_climb_the_loft dw.sys matches 1.. run bossbar set gallery:limit_climb_the_loft visible false
function gallery:mode_the_long_hall_settle
