advancement revoke @s only gallery:factor_interact
function gallery:cast_factor
execute if score @s dw.cast matches 0 run dialog show @s gallery:factor_factor_root
execute if score @s dw.cast matches 1 run function gallery:bark_factor_1
