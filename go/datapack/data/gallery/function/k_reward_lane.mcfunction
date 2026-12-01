scoreboard players remove #lane dw.wave 1
scoreboard players add #wcred_lane dw.sys 1
execute if score #kf_w_lane dw.sys matches ..1 run function gallery:on_kill_w_lane
advancement revoke @s only gallery:k_lane
