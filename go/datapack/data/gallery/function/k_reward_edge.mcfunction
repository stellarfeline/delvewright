scoreboard players remove #edge dw.wave 1
scoreboard players add #wcred_edge dw.sys 1
execute if score #kf_w_edge dw.sys matches ..0 run function gallery:on_kill_w_edge
advancement revoke @s only gallery:k_edge
