scoreboard players remove #loft_bat dw.wave 1
scoreboard players add #wcred_loft_bat dw.sys 1
execute if score #kf_w_loft_bat dw.sys matches ..0 run function gallery:on_kill_w_loft_bat
advancement revoke @s only gallery:k_loft_bat
