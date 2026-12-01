advancement revoke @s only gallery:press_ferry_tiller
execute if score #party dw.f_boarded matches 1 run tag @s add dw_acted_trig_ferry_tiller
execute if score #party dw.f_boarded matches 1 run function gallery:trig_ferry_tiller
