scoreboard players remove #lt_climb_the_loft dw.sys 1
function gallery:limit_show_o_climb_the_loft
execute if score #lt_climb_the_loft dw.sys matches 1.. run schedule function gallery:limit_tick_o_climb_the_loft 20t replace
